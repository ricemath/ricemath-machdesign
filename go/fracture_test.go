package machdesign_test

import (
	"errors"
	"math"
	"testing"

	md "github.com/ricemath/ricemath-machdesign/go"
	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

type fracFn struct {
	plain func(v []float64) (float64, error)
	prop  func(v, s []float64) (md.Propagated, error)
}

func fracTable() map[string]fracFn {
	return map[string]fracFn{
		"notch_factor": {func(v []float64) (float64, error) { return md.FatigueNotchFactor(v[0], v[1]) },
			func(v, s []float64) (md.Propagated, error) { return md.FatigueNotchFactorPropagate(v, s, nil) }},
		"peterson": {func(v []float64) (float64, error) { return md.NotchSensitivityPeterson(v[0], v[1]) },
			func(v, s []float64) (md.Propagated, error) { return md.NotchSensitivityPetersonPropagate(v, s, nil) }},
		"neuber": {func(v []float64) (float64, error) { return md.NotchSensitivityNeuber(v[0], v[1]) },
			func(v, s []float64) (md.Propagated, error) { return md.NotchSensitivityNeuberPropagate(v, s, nil) }},
		"intensity": {func(v []float64) (float64, error) { return md.ModeIStressIntensity(v[0], v[1], v[2]) },
			func(v, s []float64) (md.Propagated, error) { return md.ModeIStressIntensityPropagate(v, s, nil) }},
		"critical": {func(v []float64) (float64, error) { return md.CriticalCrackLength(v[0], v[1], v[2]) },
			func(v, s []float64) (md.Propagated, error) { return md.CriticalCrackLengthPropagate(v, s, nil) }},
		"c_si": {func(v []float64) (float64, error) { return md.ParisCToSI(v[0], v[1]) },
			func(v, s []float64) (md.Propagated, error) { return md.ParisCToSIPropagate(v, s, nil) }},
		"sines": {func(v []float64) (float64, error) { return md.SinesCriterion(v[0], v[1], v[2], v[3]) },
			func(v, s []float64) (md.Propagated, error) { return md.SinesCriterionPropagate(v, s, nil) }},
		"crossland": {func(v []float64) (float64, error) { return md.CrosslandCriterion(v[0], v[1], v[2], v[3]) },
			func(v, s []float64) (md.Propagated, error) { return md.CrosslandCriterionPropagate(v, s, nil) }},
		"sines_beta": {func(v []float64) (float64, error) { return md.SinesBeta(v[0]) },
			func(v, s []float64) (md.Propagated, error) { return md.SinesBetaPropagate(v, s, nil) }},
		"crossland_alpha": {func(v []float64) (float64, error) { return md.CrosslandAlpha(v[0], v[1]) },
			func(v, s []float64) (md.Propagated, error) { return md.CrosslandAlphaPropagate(v, s, nil) }},
	}
}

// TestReplayFracture replays the fracture rows of the reference data (the Paris cycle rows are not ported yet).
func TestReplayFracture(t *testing.T) {
	rows, err := fixture.Load("mach_fracture.tsv")
	if err != nil {
		t.Fatal(err)
	}
	table := fracTable()
	seen := map[string]bool{}
	for _, r := range rows {
		f, ok := table[r.Name]
		if !ok {
			continue
		}
		seen[r.Name] = true
		got, err := f.plain(r.Inputs)
		if err != nil || !near(got, r.Result) {
			t.Errorf("%s: got %v, %v want %v", r.Name, got, err, r.Result)
		}
		p, err := f.prop(r.Inputs, make([]float64, len(r.Inputs)))
		if err != nil {
			t.Fatal(err)
		}
		scale := 0.0
		for _, g := range r.Grad {
			scale = math.Max(scale, math.Abs(g))
		}
		for i, g := range r.Grad {
			if math.Abs(p.Gradient[i]-g) > 1e-8*scale {
				t.Errorf("%s gradient %d: got %v want %v", r.Name, i, p.Gradient[i], g)
			}
		}
	}
	for name := range table {
		if !seen[name] {
			t.Errorf("no reference row for %s", name)
		}
	}
}

func TestFractureInvalid(t *testing.T) {
	_, e1 := md.FatigueNotchFactor(0.5, 0.5)
	_, e2 := md.NotchSensitivityPeterson(0, 1e-3)
	_, e3 := md.NotchSensitivityNeuber(1e-3, -1)
	_, e4 := md.ModeIStressIntensity(1e8, 0, 1.1)
	_, e5 := md.CriticalCrackLength(5e7, 0, 1.1)
	_, e6 := md.ParisCToSI(0, 3)
	_, e7 := md.SinesCriterion(-1, 0, 0.5, 1e8)
	_, e8 := md.CrosslandCriterion(0, -1e8, 1, 1e8)
	_, e9 := md.SinesBeta(0)
	_, e10 := md.CrosslandAlpha(1e8, 0)
	for _, c := range []struct {
		err  error
		name string
	}{{e1, "kt"}, {e2, "r"}, {e3, "rho"}, {e4, "a"}, {e5, "sigma"}, {e6, "c"}, {e7, "tau_oct_a"}, {e8, "loads"}, {e9, "f"}, {e10, "f"}} {
		var e *md.Error
		if !errors.Is(c.err, md.ErrOutOfRange) || !errors.As(c.err, &e) || e.Name != c.name {
			t.Errorf("%s: wrong error %v", c.name, c.err)
		}
	}
	if _, err := md.SinesBeta(math.NaN()); !errors.Is(err, md.ErrNotFinite) {
		t.Errorf("NaN: %v", err)
	}
}

func TestFractureUncertain(t *testing.T) {
	u, err := md.ModeIStressIntensityU(md.Measured{Value: 1e8, StdDev: 1e6}, md.Exact(1e-3), md.Exact(1.12))
	if err != nil || !near(u.StdDev, u.Value*0.01) {
		t.Fatalf("got %v %v", u, err)
	}
}
