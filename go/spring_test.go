package machdesign

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

func close(t *testing.T, name string, got, want, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol*math.Max(math.Abs(want), 1e-300) {
		t.Errorf("%s: %v vs %v", name, got, want)
	}
}

// checkGrad compares a gradient with a fixture row: 1e-9 of the largest entry for small entries.
func checkGrad(t *testing.T, name string, got, want []float64) {
	t.Helper()
	scale := 0.0
	for _, v := range want {
		scale = math.Max(scale, math.Abs(v))
	}
	for i := range want {
		if math.Abs(want[i]) < 1e-12*scale {
			if math.Abs(got[i]) > 1e-9*scale {
				t.Errorf("%s[%d]: %v vs %v", name, i, got[i], want[i])
			}
		} else {
			close(t, name, got[i], want[i], 1e-8)
		}
	}
}

func rows(t *testing.T, prefix string) []fixture.Row {
	t.Helper()
	r, err := fixture.Rows("mach_cbs.tsv", prefix)
	if err != nil {
		t.Fatal(err)
	}
	if len(r) == 0 {
		t.Fatalf("no fixture rows for %s", prefix)
	}
	return r
}

func TestSpringReplay(t *testing.T) {
	for _, r := range rows(t, "spring_direct_shear_factor") {
		v, err := HelicalSpringDirectShearFactor(r.X[0])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := HelicalSpringDirectShearFactorPropagate([1]float64{r.X[0]}, [1]float64{0}, nil)
		if err != nil {
			t.Fatal(err)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
	for _, r := range rows(t, "spring_stress_k") {
		v, err := HelicalSpringStressK(r.X[0], r.X[1], r.X[2], r.X[3])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := HelicalSpringStressKPropagate([4]float64(r.X), [4]float64{}, nil)
		if err != nil {
			t.Fatal(err)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
	for _, r := range rows(t, "spring_stress") {
		v, err := HelicalSpringStress(r.X[0], r.X[1], r.X[2])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := HelicalSpringStressPropagate([3]float64(r.X), [3]float64{}, nil)
		if err != nil {
			t.Fatal(err)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
	for _, r := range rows(t, "spring_rate") {
		v, err := HelicalSpringRate(r.X[0], r.X[1], r.X[2], r.X[3])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := HelicalSpringRatePropagate([4]float64(r.X), [4]float64{}, nil)
		if err != nil {
			t.Fatal(err)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
	for prefix, hold := range map[string]EndHold{"spring_surge_both": HoldBothHeld, "spring_surge_one": HoldOneFree} {
		for _, r := range rows(t, prefix) {
			v, err := HelicalSpringSurgeFrequency(hold, r.X[0], r.X[1], r.X[2], r.X[3], r.X[4])
			if err != nil {
				t.Fatal(err)
			}
			close(t, r.Name, v, r.Value, 1e-12)
		}
	}
}

func TestSpringEnds(t *testing.T) {
	cases := []struct {
		end           EndType
		active, solid float64
	}{
		{EndPlain, 8, 9 * 0.002},
		{EndPlainGround, 7, 8 * 0.002},
		{EndSquared, 6, 9 * 0.002},
		{EndSquaredGround, 6, 8 * 0.002},
	}
	for _, c := range cases {
		a, err := HelicalSpringActiveCoils(c.end, 8)
		if err != nil {
			t.Fatal(err)
		}
		close(t, "active", a, c.active, 1e-15)
		s, err := HelicalSpringSolidLength(c.end, 0.002, 8)
		if err != nil {
			t.Fatal(err)
		}
		close(t, "solid", s, c.solid, 1e-15)
	}
}

func TestSpringUncertainValue(t *testing.T) {
	// Independent inputs: the standard deviation is the root of the sum of squares.
	f, d, dm := Exact(100), Exact(0.002), Exact(0.016)
	f, _ = NewMeasured(100, 2)
	u, err := HelicalSpringStressU(f, dm, d)
	if err != nil {
		t.Fatal(err)
	}
	p, _ := HelicalSpringStressPropagate([3]float64{100, 0.016, 0.002}, [3]float64{2, 0, 0}, nil)
	close(t, "value", u.Value, p.Output.Value, 1e-15)
	close(t, "std_dev", u.StdDev, math.Abs(p.Gradient[0])*2, 1e-12)
	// A full positive correlation of two equal relative inputs.
	corr := [][]float64{{1, 1, 0}, {1, 1, 0}, {0, 0, 1}}
	q, err := HelicalSpringStressPropagate([3]float64{100, 0.016, 0.002}, [3]float64{1, 0.001, 0}, corr)
	if err != nil {
		t.Fatal(err)
	}
	want := math.Abs(q.Gradient[0] + q.Gradient[1]*0.001)
	if q.Output.StdDev < 0 || want < 0 {
		t.Fatal("negative std dev")
	}
	close(t, "corr", q.Output.StdDev, math.Abs(q.Gradient[0]*1+q.Gradient[1]*0.001), 1e-12)
}

func TestSpringInvalidInputs(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	type bad struct {
		name string
		err  error
		kind error
		arg  string
	}
	_, e1 := HelicalSpringDirectShearFactor(0)
	_, e2 := HelicalSpringDirectShearFactor(nan)
	_, e3 := HelicalSpringStress(1, 0, 1)
	_, e4 := HelicalSpringStressK(1, 1, 1, -1)
	_, e5 := HelicalSpringRate(80e9, 0.002, inf, 10)
	_, e6 := HelicalSpringActiveCoils(EndSquared, 2)
	_, e7 := HelicalSpringSolidLength(EndPlain, 0, 5)
	_, e8 := HelicalSpringSurgeFrequency(HoldBothHeld, 80e9, 0.002, 0.016, 10, 0)
	for _, b := range []bad{
		{"factor", e1, ErrOutOfRange, "c"}, {"factor nan", e2, ErrNotFinite, "c"},
		{"stress", e3, ErrOutOfRange, "d_mean"}, {"stress_k", e4, ErrOutOfRange, "k"},
		{"rate", e5, ErrNotFinite, "d_mean"}, {"active", e6, ErrOutOfRange, "nt"},
		{"solid", e7, ErrOutOfRange, "d"}, {"surge", e8, ErrOutOfRange, "rho"},
	} {
		var e *Error
		if !errors.Is(b.err, b.kind) || !errors.As(b.err, &e) || e.Argument != b.arg {
			t.Errorf("%s: %v", b.name, b.err)
		}
	}
	// Uncertain forms.
	if _, err := NewMeasured(1, -1); !errors.Is(err, ErrBadStdDev) {
		t.Error("negative std dev")
	}
	if _, err := HelicalSpringRatePropagate([4]float64{1, 1, 1, 1}, [4]float64{inf, 0, 0, 0}, nil); !errors.Is(err, ErrBadStdDev) {
		t.Error("infinite std dev")
	}
	if _, err := HelicalSpringRatePropagate([4]float64{1, 1, 1, 1}, [4]float64{}, [][]float64{{2}}); !errors.Is(err, ErrBadCorrelation) {
		t.Error("bad correlation shape")
	}
	bad2 := [][]float64{{1, 2}, {2, 1}}
	if _, err := HelicalSpringDirectShearFactorPropagate([1]float64{1}, [1]float64{0}, bad2); !errors.Is(err, ErrBadCorrelation) {
		t.Error("bad correlation")
	}
	if _, err := HelicalSpringRateU(Exact(1), Exact(1), Exact(0), Exact(1)); !errors.Is(err, ErrOutOfRange) {
		t.Error("U form plain error")
	}
}
