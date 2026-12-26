package machdesign

import "math"

const (
	tolCorr = 1e-12 // tolerance of the correlation checks (not a physical value)
	tolRel  = 1e-9  // relative tolerance of the checks (not a physical value)
)

// Measured is a number with its standard deviation.
type Measured struct {
	value  float64
	stdDev float64
}

// NewMeasured makes a Measured. The standard deviation must be finite and not negative.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if math.IsNaN(stdDev) || math.IsInf(stdDev, 0) || stdDev < 0 {
		return Measured{}, &Error{Kind: KindBadStdDev}
	}
	return Measured{value, stdDev}, nil
}

// Exact makes a Measured with standard deviation 0.
func Exact(value float64) Measured { return Measured{value: value} }

// Value is the number.
func (m Measured) Value() float64 { return m.value }

// StdDev is the standard deviation.
func (m Measured) StdDev() float64 { return m.stdDev }

// WarningKind names a note on a result.
type WarningKind int

// WarningNearLimit: an input is near a limit of a branch of the formula.
const WarningNearLimit WarningKind = iota + 1

// Warning is a note on a result.
type Warning struct {
	Kind  WarningKind
	Input string
}

// Uncertain is a result with its standard deviation and an optional note.
type Uncertain struct {
	Value   float64
	StdDev  float64
	Warning *Warning
}

// Propagated is an Uncertain result with the gradient of the result for each input.
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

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

func badCorr(reason string) error { return &Error{Kind: KindBadCorrelation, Reason: reason} }

func checkCorrelation(r [][]float64, n int) error {
	if len(r) != n {
		return badCorr("is not square with the size of the inputs")
	}
	for i := range r {
		if len(r[i]) != n {
			return badCorr("is not square with the size of the inputs")
		}
	}
	for i := 0; i < n; i++ {
		if math.Abs(r[i][i]-1) > tolCorr {
			return badCorr("has a diagonal other than 1")
		}
		for j := 0; j < n; j++ {
			if math.IsNaN(r[i][j]) || math.IsInf(r[i][j], 0) ||
				math.Abs(r[i][j]-r[j][i]) > tolCorr || math.Abs(r[i][j]) > 1+tolCorr {
				return badCorr("is not symmetric or has an entry outside -1 to 1")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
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
					return badCorr("is not positive semidefinite")
				}
				l[i][i] = math.Sqrt(math.Max(s, 0))
			case l[j][j] > tolRel:
				l[i][j] = s / l[j][j]
			case math.Abs(s) > tolRel:
				return badCorr("is not positive semidefinite")
			}
		}
	}
	return nil
}

// finish turns an evaluation into a Propagated result.
func finish(ev eval, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	for _, s := range stdDevs {
		if math.IsNaN(s) || math.IsInf(s, 0) || s < 0 {
			return Propagated{}, &Error{Kind: KindBadStdDev}
		}
	}
	if correlation != nil {
		if err := checkCorrelation(correlation, len(stdDevs)); err != nil {
			return Propagated{}, err
		}
	}
	if math.IsInf(ev.value, 0) {
		return Propagated{}, &Error{Kind: KindUnavailable, Reason: "no load"}
	}
	if math.IsNaN(ev.value) {
		return Propagated{}, notFinite("result")
	}
	for _, g := range ev.grad {
		if math.IsNaN(g) || math.IsInf(g, 0) {
			return Propagated{}, &Error{Kind: KindUnavailable, Reason: "the derivative is not finite at this point"}
		}
	}
	sd := variance(ev.grad, stdDevs, correlation)
	var warning *Warning
	for _, s := range ev.seams {
		if !math.IsInf(s.dist, 0) && !math.IsNaN(s.dist) && math.Abs(s.dist) <= 2*variance(s.grad, stdDevs, correlation) {
			warning = &Warning{Kind: WarningNearLimit, Input: s.name}
		}
	}
	return Propagated{
		Output:   Uncertain{Value: ev.value, StdDev: sd, Warning: warning},
		Gradient: append([]float64(nil), ev.grad...),
	}, nil
}

// propagate is the shared body of the _Propagate forms.
func propagate(ev eval, err error, stdDevs []float64, correlation [][]float64) (Propagated, error) {
	if err != nil {
		return Propagated{}, err
	}
	return finish(ev, stdDevs, correlation)
}

// uForm is the shared body of the U forms: inputs are independent.
func uForm(ev func([]float64) (eval, error), in ...Measured) (Uncertain, error) {
	v := make([]float64, len(in))
	s := make([]float64, len(in))
	for i, m := range in {
		v[i], s[i] = m.value, m.stdDev
	}
	e, err := ev(v)
	p, err := propagate(e, err, s, nil)
	return p.Output, err
}
