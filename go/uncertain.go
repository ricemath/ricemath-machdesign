package machdesign

import (
	"fmt"
	"math"
)

// Measured is a number with its standard deviation (0 means exact).
type Measured struct{ Value, StdDev float64 }

// NewMeasured checks the standard deviation: it must be finite and not negative.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if math.IsNaN(stdDev) || math.IsInf(stdDev, 0) || stdDev < 0 {
		return Measured{}, &UncertainError{Kind: UncBadStdDev}
	}
	return Measured{value, stdDev}, nil
}

// Exact is a number with standard deviation 0.
func Exact(value float64) Measured { return Measured{value, 0} }

// WarningKind is the kind of a warning.
type WarningKind string

// The kinds of warning.
const (
	NearLimit          WarningKind = "near_limit"
	OutsideCalibration WarningKind = "outside_calibration"
)

// Warning tells that a result is near a limit of its formula.
type Warning struct {
	Kind  WarningKind
	Input string
}

func (w Warning) String() string { return fmt.Sprintf("%s: %s", w.Kind, w.Input) }

// Uncertain is a result with a standard deviation and an optional warning.
type Uncertain struct {
	Value, StdDev float64
	Warning       *Warning
}

func (u Uncertain) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += fmt.Sprintf(" (warning: %s)", u.Warning)
	}
	return s
}

// Propagated is the result of a Propagate form: the output and the gradient.
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

// UncertainKind is the kind of an UncertainError.
type UncertainKind string

// The kinds of uncertain error. A plain Error comes back as it is, not as an UncertainError.
const (
	UncBadStdDev      UncertainKind = "bad_std_dev"
	UncBadCorrelation UncertainKind = "bad_correlation"
	UncUnavailable    UncertainKind = "unavailable"
)

// UncertainError is the error of the uncertain forms. Detail is the input name or the reason.
type UncertainError struct {
	Kind   UncertainKind
	Detail string
}

// Sentinels for errors.Is.
var (
	ErrBadStdDev      = &UncertainError{Kind: UncBadStdDev}
	ErrBadCorrelation = &UncertainError{Kind: UncBadCorrelation}
	ErrUnavailable    = &UncertainError{Kind: UncUnavailable}
)

func (e *UncertainError) Error() string {
	switch e.Kind {
	case UncBadStdDev:
		if e.Detail == "" {
			return "std_dev is negative, infinite or NaN"
		}
		return fmt.Sprintf("std_dev of input `%s` is negative, infinite or NaN", e.Detail)
	case UncBadCorrelation:
		return "correlation matrix " + e.Detail
	default:
		return "unavailable: " + e.Detail
	}
}

// Is matches the same kind, and the same detail when the target has one.
func (e *UncertainError) Is(target error) bool {
	t, ok := target.(*UncertainError)
	return ok && t.Kind == e.Kind && (t.Detail == "" || t.Detail == e.Detail)
}

const (
	tolCorr = 1e-12
	tolRel  = 1e-9
)

func variance(g, u []float64, r [][]float64) float64 {
	s := 0.0
	for i := range g {
		for j := range g {
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			s += g[i] * g[j] * u[i] * u[j] * rij
		}
	}
	return math.Sqrt(math.Max(s, 0))
}

func checkCorrelation(r [][]float64) error {
	bad := func(reason string) error { return &UncertainError{Kind: UncBadCorrelation, Detail: reason} }
	n := len(r)
	l := make([][]float64, n)
	for i := range r {
		l[i] = make([]float64, n)
		if len(r[i]) != n {
			return bad("is not square")
		}
	}
	for i := 0; i < n; i++ {
		if math.Abs(r[i][i]-1) > tolCorr {
			return bad("has a diagonal other than 1")
		}
		for j := 0; j < n; j++ {
			x := r[i][j]
			if math.IsNaN(x) || math.IsInf(x, 0) || math.Abs(x-r[j][i]) > tolCorr || math.Abs(x) > 1+tolCorr {
				return bad("is not symmetric or has an entry outside -1 to 1")
			}
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			s := r[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			switch {
			case i == j:
				if s < -tolRel {
					return bad("is not positive semidefinite")
				}
				l[i][i] = math.Sqrt(math.Max(s, 0))
			case l[j][j] > tolRel:
				l[i][j] = s / l[j][j]
			case math.Abs(s) > tolRel:
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

// finish builds the Propagated result from an evaluation (spec/uncertainty.md).
func finish(ev eval, stdDevs []float64, corr [][]float64) (Propagated, error) {
	if len(stdDevs) != len(ev.grad) || (corr != nil && len(corr) != len(ev.grad)) {
		return Propagated{}, &UncertainError{Kind: UncBadCorrelation, Detail: "has the wrong size"}
	}
	for _, s := range stdDevs {
		if math.IsNaN(s) || math.IsInf(s, 0) || s < 0 {
			return Propagated{}, &UncertainError{Kind: UncBadStdDev}
		}
	}
	if corr != nil {
		if err := checkCorrelation(corr); err != nil {
			return Propagated{}, err
		}
	}
	if math.IsInf(ev.value, 0) {
		return Propagated{}, &UncertainError{Kind: UncUnavailable, Detail: "no load"}
	}
	if math.IsNaN(ev.value) {
		return Propagated{}, &Error{Kind: KindNotFinite, Name: "result"}
	}
	for _, g := range ev.grad {
		if math.IsNaN(g) || math.IsInf(g, 0) {
			return Propagated{}, &UncertainError{Kind: UncUnavailable, Detail: "the derivative is not finite at this point"}
		}
	}
	grad := append([]float64(nil), ev.grad...)
	return Propagated{Output: Uncertain{Value: ev.value, StdDev: variance(grad, stdDevs, corr)}, Gradient: grad}, nil
}

// evalFn evaluates a function with its gradient.
type evalFn func(v []float64) (eval, error)

func propagate(f evalFn, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	ev, err := f(values)
	if err != nil {
		return Propagated{}, err
	}
	return finish(ev, stdDevs, corr)
}

func measured(f evalFn, in ...Measured) (Uncertain, error) {
	v, s := make([]float64, len(in)), make([]float64, len(in))
	for i, m := range in {
		v[i], s[i] = m.Value, m.StdDev
	}
	p, err := propagate(f, v, s, nil)
	return p.Output, err
}
