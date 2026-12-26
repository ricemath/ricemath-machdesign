package machdesign

import (
	"errors"
	"math"
	"testing"
)

func TestFractureReplay(t *testing.T) {
	f := "mach_fracture.tsv"
	replayFile(t, f, "notch_factor", 2,
		func(x []float64) (float64, error) { return FatigueNotchFactor(x[0], x[1]) },
		func(x []float64) (Propagated, error) {
			return FatigueNotchFactorPropagate([2]float64(x), [2]float64{}, nil)
		})
	replayFile(t, f, "peterson", 2,
		func(x []float64) (float64, error) { return NotchSensitivityPeterson(x[0], x[1]) },
		func(x []float64) (Propagated, error) {
			return NotchSensitivityPetersonPropagate([2]float64(x), [2]float64{}, nil)
		})
	replayFile(t, f, "neuber", 2,
		func(x []float64) (float64, error) { return NotchSensitivityNeuber(x[0], x[1]) },
		func(x []float64) (Propagated, error) {
			return NotchSensitivityNeuberPropagate([2]float64(x), [2]float64{}, nil)
		})
	replayFile(t, f, "intensity", 2,
		func(x []float64) (float64, error) { return ModeIStressIntensity(x[0], x[1], x[2]) },
		func(x []float64) (Propagated, error) {
			return ModeIStressIntensityPropagate([3]float64(x), [3]float64{}, nil)
		})
	replayFile(t, f, "critical", 2,
		func(x []float64) (float64, error) { return CriticalCrackLength(x[0], x[1], x[2]) },
		func(x []float64) (Propagated, error) {
			return CriticalCrackLengthPropagate([3]float64(x), [3]float64{}, nil)
		})
	replayFile(t, f, "c_si", 2,
		func(x []float64) (float64, error) { return ParisCToSi(x[0], x[1]) },
		func(x []float64) (Propagated, error) { return ParisCToSiPropagate([2]float64(x), [2]float64{}, nil) })
	replayFile(t, f, "paris", 5,
		func(x []float64) (float64, error) { return ParisCycles(x[0], x[1], x[2], x[3], x[4], x[5]) },
		func(x []float64) (Propagated, error) {
			return ParisCyclesPropagate([6]float64(x), [6]float64{}, nil)
		})
	replayFile(t, f, "sines", 2,
		func(x []float64) (float64, error) { return SinesCriterion(x[0], x[1], x[2], x[3]) },
		func(x []float64) (Propagated, error) {
			return SinesCriterionPropagate([4]float64(x), [4]float64{}, nil)
		})
	replayFile(t, f, "crossland", 2,
		func(x []float64) (float64, error) { return CrosslandCriterion(x[0], x[1], x[2], x[3]) },
		func(x []float64) (Propagated, error) {
			return CrosslandCriterionPropagate([4]float64(x), [4]float64{}, nil)
		})
	replayFile(t, f, "sines_beta", 1,
		func(x []float64) (float64, error) { return SinesBeta(x[0]) },
		func(x []float64) (Propagated, error) { return SinesBetaPropagate([1]float64(x), [1]float64{}, nil) })
	replayFile(t, f, "crossland_alpha", 2,
		func(x []float64) (float64, error) { return CrosslandAlpha(x[0], x[1]) },
		func(x []float64) (Propagated, error) {
			return CrosslandAlphaPropagate([2]float64(x), [2]float64{}, nil)
		})
}

func TestFractureGeometryForm(t *testing.T) {
	c := 1e-23
	plainN, _ := ParisCycles(1e-3, 1e-2, 100e6, 1.12, c, 2.5)
	for _, k := range []int{1, 2, 7} {
		n, err := ParisCyclesWithGeometry(1e-3, 1e-2, 100e6, c, 2.5, nil, k, func(float64) float64 { return 1.12 })
		if err != nil {
			t.Fatal(err)
		}
		close(t, "constant y", n, plainN, 1e-12)
	}
	y := func(a float64) float64 { return 1.12 + 20*a }
	coarse, _ := ParisCyclesWithGeometry(1e-3, 1e-2, 100e6, c, 3, nil, 1, y)
	fine, _ := ParisCyclesWithGeometry(1e-3, 1e-2, 100e6, c, 3, nil, 32, y)
	close(t, "converges", coarse, fine, 1e-9)

	kic := 50e6
	one := func(float64) float64 { return 1.12 }
	if _, err := ParisCyclesWithGeometry(1e-3, 1e-2, 100e6, c, 3, &kic, 4, one); err != nil {
		t.Error(err)
	}
	_, err := ParisCyclesWithGeometry(1e-3, 0.07, 100e6, c, 3, &kic, 4, one)
	if !errors.Is(err, ErrOutOfRange) || argOf(err) != "af" {
		t.Errorf("critical length: %v", err)
	}
	if _, err := ParisCyclesWithGeometry(1e-3, 0.07, 100e6, c, 3, nil, 4, one); err != nil {
		t.Error(err)
	}
}

func TestFractureUAndNeuberZero(t *testing.T) {
	p, err := NotchSensitivityNeuberPropagate([2]float64{1e-3, 0}, [2]float64{}, nil)
	if err != nil || p.Gradient[0] != 0 || p.Gradient[1] != 0 {
		t.Errorf("neuber zero: %+v %v", p, err)
	}
	u, err := ModeIStressIntensityU(Measured{100e6, 1e6}, Exact(0.01), Exact(1.12))
	if err != nil {
		t.Fatal(err)
	}
	close(t, "u", u.StdDev, 1.12*1e6*math.Sqrt(math.Pi*0.01), 1e-12)
}

func TestFractureInvalidInputs(t *testing.T) {
	nan := math.NaN()
	one := func(float64) float64 { return 1 }
	neg := func(float64) float64 { return -1 }
	_, e1 := FatigueNotchFactor(0.9, 0.5)
	_, e2 := FatigueNotchFactor(2, 1.5)
	_, e3 := NotchSensitivityPeterson(0, 1e-4)
	_, e4 := NotchSensitivityPeterson(1e-3, -1)
	_, e5 := NotchSensitivityNeuber(1e-3, nan)
	_, e6 := ModeIStressIntensity(1, 0, 1)
	_, e7 := CriticalCrackLength(1, 0, 1)
	_, e8 := ParisCToSi(0, 3)
	_, e9 := ParisCycles(1e-2, 1e-3, 1e8, 1, 1e-23, 3)
	_, e10 := ParisCycles(1e-3, 1e-2, 1e8, 1, 1e-23, math.Inf(1))
	_, e11 := ParisCyclesWithGeometry(1e-3, 1e-2, 1e8, 1e-23, 3, nil, 0, one)
	_, e12 := ParisCyclesWithGeometry(1e-3, 1e-2, 1e8, 1e-23, 3, nil, 2, neg)
	_, e13 := SinesCriterion(0, 0, 0.5, 1)
	_, e14 := CrosslandCriterion(-1, 0, 0.5, 1)
	_, e15 := SinesBeta(0)
	_, e16 := CrosslandAlpha(1, 0)
	for i, c := range []struct {
		err  error
		kind error
		arg  string
	}{
		{e1, ErrOutOfRange, "kt"}, {e2, ErrOutOfRange, "q"}, {e3, ErrOutOfRange, "r"},
		{e4, ErrOutOfRange, "a"}, {e5, ErrNotFinite, "rho"}, {e6, ErrOutOfRange, "a"},
		{e7, ErrOutOfRange, "sigma"}, {e8, ErrOutOfRange, "c"}, {e9, ErrOutOfRange, "af"},
		{e10, ErrNotFinite, "m"}, {e11, ErrOutOfRange, "intervals"}, {e12, ErrOutOfRange, "y"},
		{e13, ErrOutOfRange, "loads"}, {e14, ErrOutOfRange, "sqrt_j2_a"}, {e15, ErrOutOfRange, "f"},
		{e16, ErrOutOfRange, "f"},
	} {
		var e *Error
		if !errors.Is(c.err, c.kind) || !errors.As(c.err, &e) || e.Argument != c.arg {
			t.Errorf("case %d: want %v %s, got %v", i, c.kind, c.arg, c.err)
		}
	}
}
