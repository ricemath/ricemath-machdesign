package machdesign

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

const mega = 1e6

// replayFatigue checks the value of the plain call and the value and gradient of the propagate form
// against each row of tests/data/fatigue.tsv (the tolerances of tests/fatigue.rs).
func replayFatigue(t *testing.T, name string, plain func(x []float64) float64, prop func(x []float64) Propagated) {
	t.Helper()
	for _, r := range fatigueRows(t, "fatigue.tsv", name) {
		v := plain(r.X)
		close(t, r.Name, v, r.Value, 1e-12)
		p := prop(r.X)
		if p.Output.Value != v {
			t.Errorf("%s: propagate value %v vs plain %v", r.Name, p.Output.Value, v)
		}
		scale := 0.0
		for _, g := range r.Grad {
			scale = math.Max(scale, math.Abs(g))
		}
		for i, want := range r.Grad {
			got := p.Gradient[i]
			switch {
			case math.Abs(want) < 1e-14*math.Abs(r.Value):
				if math.Abs(got) > 1e-12*math.Abs(r.Value) {
					t.Errorf("%s[%d]: %v is not 0", r.Name, i, got)
				}
			case r.X[i] != 0:
				if math.Abs(got-want) > 1e-9*scale {
					t.Errorf("%s[%d]: %v vs %v", r.Name, i, got, want)
				}
			}
		}
	}
}

func fatigueRows(t *testing.T, file, prefix string) []fixture.Row {
	t.Helper()
	r, err := fixture.Rows(file, prefix)
	if err != nil {
		t.Fatal(err)
	}
	if len(r) == 0 {
		t.Fatalf("no fixture rows for %s", prefix)
	}
	return r
}

func arr4(x []float64) [4]float64 { return [4]float64(x) }

func factor(t *testing.T, f SafetyFactor, err error) float64 {
	t.Helper()
	if err != nil || f.NoLoad {
		t.Fatalf("factor: %v %v", f, err)
	}
	return f.Value
}

func TestFatigueReplay(t *testing.T) {
	set := SizeFactorNASARP1123
	replayFatigue(t, "endurance_limit_estimate",
		func(x []float64) float64 {
			v, err := EnduranceLimitEstimate(x[0])
			if err != nil {
				t.Fatal(err)
			}
			return v
		},
		func(x []float64) Propagated {
			p, err := EnduranceLimitEstimatePropagate(DefaultSettings(), [1]float64{x[0]}, [1]float64{1e6}, nil)
			if err != nil {
				t.Fatal(err)
			}
			return p
		})
	replayFatigue(t, "size_factor",
		func(x []float64) float64 {
			v, err := SizeFactor(set, x[0])
			if err != nil {
				t.Fatal(err)
			}
			return v
		},
		func(x []float64) Propagated {
			p, err := SizeFactorPropagate(set, [1]float64{x[0]}, [1]float64{1e-4}, nil)
			if err != nil {
				t.Fatal(err)
			}
			return p
		})
	replayFatigue(t, "surface_factor",
		func(x []float64) float64 {
			v, err := SurfaceFactor(x[0], x[1], x[2])
			if err != nil {
				t.Fatal(err)
			}
			return v
		},
		func(x []float64) Propagated {
			p, err := SurfaceFactorPropagate([3]float64(x), [3]float64{1e6, 0.01, 0.001}, nil)
			if err != nil {
				t.Fatal(err)
			}
			return p
		})
	for _, r := range fatigueRows(t, "fatigue.tsv", "marin_endurance_limit") {
		x := r.X
		f := MarinFactors{Surface: &x[1], Size: &x[2], Load: &x[3], Temperature: &x[4], Reliability: &x[5], Miscellaneous: &x[6]}
		m, err := MarinEnduranceLimit(x[0], f)
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, m.Value, r.Value, 1e-12)
		if m.Used != [6]bool{true, true, true, true, true, true} {
			t.Errorf("used: %v", m.Used)
		}
		p, err := MarinEnduranceLimitPropagate([7]float64(x), [7]float64{1e6, 0.01, 0.01, 0.01, 0.01, 0.01, 0.01}, nil, m.Used)
		if err != nil {
			t.Fatal(err)
		}
		for i := range r.Grad {
			close(t, r.Name, p.Gradient[i], r.Grad[i], 1e-9)
		}
	}
	replayFatigue(t, "basquin_strength",
		func(x []float64) float64 {
			v, err := BasquinStrength(x[0], x[1], x[2], x[3])
			if err != nil {
				t.Fatal(err)
			}
			return v
		},
		func(x []float64) Propagated {
			p, err := BasquinStrengthPropagate(arr4(x), [4]float64{1, 1e6, 1e6, 0.01}, nil)
			if err != nil {
				t.Fatal(err)
			}
			return p
		})
	replayFatigue(t, "basquin_cycles",
		func(x []float64) float64 {
			l, err := BasquinCycles(x[0], x[1], x[2], x[3])
			if err != nil || l.NoFailureExpected {
				t.Fatalf("life: %v %v", l, err)
			}
			return l.Cycles
		},
		func(x []float64) Propagated {
			p, err := BasquinCyclesPropagate(arr4(x), [4]float64{1e6, 1e6, 1e6, 0.01}, nil)
			if err != nil {
				t.Fatal(err)
			}
			return p
		})
	lines := []struct {
		name  string
		plain func(sa, sm, se, s float64) (SafetyFactor, error)
		prop  func(v, u [4]float64, c [][]float64) (Propagated, error)
	}{
		{"modified_goodman", ModifiedGoodman, ModifiedGoodmanPropagate},
		{"soderberg", Soderberg, SoderbergPropagate},
		{"gerber", Gerber, GerberPropagate},
		{"elliptic", Elliptic, EllipticPropagate},
	}
	for _, l := range lines {
		replayFatigue(t, l.name,
			func(x []float64) float64 {
				f, err := l.plain(x[0], x[1], x[2], x[3])
				return factor(t, f, err)
			},
			func(x []float64) Propagated {
				p, err := l.prop(arr4(x), [4]float64{1e6, 1e6, 1e6, 1e6}, nil)
				if err != nil {
					t.Fatal(err)
				}
				return p
			})
	}
	replayFatigue(t, "langer_first_cycle",
		func(x []float64) float64 {
			f, err := LangerFirstCycle(x[0], x[1], x[2])
			return factor(t, f, err)
		},
		func(x []float64) Propagated {
			p, err := LangerFirstCyclePropagate([3]float64(x), [3]float64{1e6, 1e6, 1e6}, nil)
			if err != nil {
				t.Fatal(err)
			}
			return p
		})
}

func TestFatigueKnownNumbers(t *testing.T) {
	sa, sm, se, sut, sy := 100*mega, 150*mega, 200*mega, 600*mega, 450*mega
	f, err := ModifiedGoodman(sa, sm, se, sut)
	close(t, "goodman", factor(t, f, err), 1.33333333333, 1e-10)
	f, err = Soderberg(sa, sm, se, sy)
	close(t, "soderberg", factor(t, f, err), 1.2, 1e-12)
	f, err = Gerber(sa, sm, se, sut)
	close(t, "gerber", factor(t, f, err), 1.65685424949, 1e-10)
	f, err = Elliptic(sa, sm, se, sy)
	close(t, "elliptic", factor(t, f, err), 1.66410058868, 1e-10)
	f, err = LangerFirstCycle(sa, sm, sy)
	close(t, "langer", factor(t, f, err), 1.8, 1e-12)
	// A mean stress below 0 gets no credit, except for Langer.
	f, err = ModifiedGoodman(sa, -80*mega, se, sut)
	close(t, "goodman compression", factor(t, f, err), 2, 1e-12)
	f, err = LangerFirstCycle(sa, -80*mega, sy)
	close(t, "langer compression", factor(t, f, err), 2.5, 1e-12)
	if f, err := Gerber(0, -5, 1, 1); err != nil || !f.NoLoad {
		t.Errorf("no load: %v %v", f, err)
	}
	if _, err := ModifiedGoodmanPropagate([4]float64{0, 0, 1, 1}, [4]float64{}, nil); !errors.Is(err, ErrUnavailable) {
		t.Errorf("no load propagate: %v", err)
	}
	s, err := BasquinStrength(1e3, 600*mega, 200*mega, 0.9)
	if err != nil {
		t.Fatal(err)
	}
	close(t, "basquin 1e3", s, 540*mega, 1e-12)
	l, err := BasquinCycles(150*mega, 600*mega, 200*mega, 0.9)
	if err != nil || !l.NoFailureExpected {
		t.Errorf("no failure: %v %v", l, err)
	}
	if _, err := BasquinCyclesU(Exact(150*mega), Exact(600*mega), Exact(200*mega), Exact(0.9)); !errors.Is(err, ErrUnavailable) {
		t.Errorf("no failure U: %v", err)
	}
	d, err := PalmgrenMinerDamage([]float64{1e4, 5e4}, []float64{1e5, 1e6})
	if err != nil {
		t.Fatal(err)
	}
	close(t, "miner", d, 0.15, 1e-12)
	m1, _ := NewMeasured(1e4, 1e3)
	m2, _ := NewMeasured(1e5, 1e4)
	u, err := PalmgrenMinerDamageU([]Measured{m1}, []Measured{m2})
	if err != nil {
		t.Fatal(err)
	}
	close(t, "miner u", u.Value, 0.1, 1e-12)
	close(t, "miner sd", u.StdDev, math.Sqrt(2e-4), 1e-12)
}

func TestFatigueUncertainForms(t *testing.T) {
	// Endurance: a seam at the limit of the rule gives the warning.
	sut, _ := NewMeasured(1390*mega, 10*mega)
	u, err := EnduranceLimitEstimateU(DefaultSettings(), sut)
	if err != nil || u.Warning == nil || u.Warning.Input != "sut" {
		t.Errorf("endurance warning: %+v %v", u, err)
	}
	// Size factor: near the boundary and the same value as the propagate form.
	d, _ := NewMeasured(0.0499, 0.001)
	u, err = SizeFactorU(SizeFactorNASARP1123, d)
	if err != nil || u.Warning == nil || u.Warning.Input != "diameter" {
		t.Errorf("size warning: %+v %v", u, err)
	}
	// Marin: a factor that is not used has no part in the result.
	se, _ := NewMeasured(300*mega, 3*mega)
	k, _ := NewMeasured(0.8, 0.01)
	mu, err := MarinEnduranceLimitU(se, [6]*Measured{&k})
	if err != nil {
		t.Fatal(err)
	}
	close(t, "marin", mu.Value, 240*mega, 1e-12)
	close(t, "marin sd", mu.StdDev, math.Hypot(0.8*3*mega, 300*mega*0.01), 1e-12)
	// Goodman: sm near 0 gives the seam warning, a far sm does not.
	near, _ := NewMeasured(1*mega, 1*mega)
	gu, err := ModifiedGoodmanU(Exact(100*mega), near, Exact(200*mega), Exact(600*mega))
	if err != nil || gu.Warning == nil || gu.Warning.Input != "sm" {
		t.Errorf("goodman warning: %+v %v", gu, err)
	}
	// Surface factor with a standard deviation on b.
	b, _ := NewMeasured(-0.085, 0.01)
	su, err := SurfaceFactorU(Exact(300*mega), Exact(1.58), b)
	if err != nil || su.StdDev <= 0 {
		t.Errorf("surface u: %+v %v", su, err)
	}
	// Basquin strength near the end of the range.
	c, _ := NewMeasured(1500, 300)
	bu, err := BasquinStrengthU(c, Exact(600*mega), Exact(200*mega), Exact(0.9))
	if err != nil || bu.Warning == nil || bu.Warning.Input != "cycles" {
		t.Errorf("basquin warning: %+v %v", bu, err)
	}
}

// checkErr tests the kind and the argument name of an error.
func checkErr(t *testing.T, name string, err error, kind error, arg string) {
	t.Helper()
	var e *Error
	if !errors.Is(err, kind) || !errors.As(err, &e) || e.Argument != arg {
		t.Errorf("%s: %v", name, err)
	}
}

func TestFatigueInvalidInputs(t *testing.T) {
	nan := math.NaN()
	_, e1 := EnduranceLimitEstimate(0)
	bad := DefaultSettings()
	bad.EnduranceLimit = "no_such_set"
	_, e2 := EnduranceLimitEstimateWith(bad, 600*mega)
	_, e3 := SizeFactor(SizeFactorNASARP1123, 0.26)
	_, e4 := SurfaceFactor(300*mega, 0, -0.1)
	load := 1.6
	_, e5 := MarinEnduranceLimit(1, MarinFactors{Load: &load})
	_, e6 := BasquinStrength(999, 600*mega, 200*mega, 0.9)
	_, e7 := BasquinCycles(600*mega, 600*mega, 200*mega, 0.9)
	_, e8 := ModifiedGoodman(-1, 0, 1, 1)
	_, e9 := Soderberg(1, 0, 0, 1)
	_, e10 := Gerber(1, nan, 1, 1)
	_, e11 := Elliptic(1, 0, 1, 0)
	_, e12 := LangerFirstCycle(1, 0, 0)
	_, e13 := PalmgrenMinerDamage([]float64{1}, []float64{1, 2})
	_, e14 := BasquinStrength(1e4, 600*mega, 200*mega, nan)
	for _, c := range []struct {
		name string
		err  error
		kind error
		arg  string
	}{
		{"endurance", e1, ErrOutOfRange, "sut"}, {"endurance set", e2, ErrBadSetting, "endurance_limit"},
		{"size", e3, ErrOutOfRange, "diameter"}, {"surface", e4, ErrOutOfRange, "a"},
		{"marin", e5, ErrOutOfRange, "load"}, {"strength", e6, ErrOutOfRange, "cycles"},
		{"cycles", e7, ErrOutOfRange, "sa"}, {"goodman", e8, ErrOutOfRange, "sa"},
		{"soderberg", e9, ErrOutOfRange, "se"}, {"gerber", e10, ErrNotFinite, "sm"},
		{"elliptic", e11, ErrOutOfRange, "strength"}, {"langer", e12, ErrOutOfRange, "sy"},
		{"miner", e13, ErrOutOfRange, "to_failure"}, {"strength f", e14, ErrNotFinite, "f"},
	} {
		checkErr(t, c.name, c.err, c.kind, c.arg)
	}
	if _, err := PalmgrenMinerDamage([]float64{-1}, []float64{1}); !errors.Is(err, ErrOutOfRange) {
		t.Errorf("miner applied: %v", err)
	}
	if _, err := SurfaceFactorPropagate([3]float64{1, 1, 1}, [3]float64{-1, 0, 0}, nil); !errors.Is(err, ErrBadStdDev) {
		t.Errorf("std dev: %v", err)
	}
}
