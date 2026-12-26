package machdesign

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

// replayFile replays each row <prefix><digits> of tests/data/<file>: the value
// of the plain call (1e-12) and the gradient of the _Propagate call.
func replayFile(t *testing.T, file, prefix string, count int,
	plainFn func(x []float64) (float64, error), prop func(x []float64) (Propagated, error)) {
	t.Helper()
	rs, err := fixture.Rows(file, prefix)
	if err != nil {
		t.Fatal(err)
	}
	if len(rs) != count {
		t.Fatalf("%s: %d fixture rows, want %d", prefix, len(rs), count)
	}
	for _, r := range rs {
		v, err := plainFn(r.X)
		if err != nil {
			t.Fatalf("%s: %v", r.Name, err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := prop(r.X)
		if err != nil {
			t.Fatalf("%s: %v", r.Name, err)
		}
		if p.Output.Value != v || p.Output.StdDev != 0 {
			t.Errorf("%s: propagate value %v vs %v", r.Name, p.Output.Value, v)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
}

func TestDriveReplay(t *testing.T) {
	f := "mach_drive.tsv"
	replayFile(t, f, "shaft_goodman", 2,
		func(x []float64) (float64, error) {
			return ShaftDiameterDeGoodman(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8])
		},
		func(x []float64) (Propagated, error) {
			return ShaftDiameterDeGoodmanPropagate([9]float64(x), [9]float64{}, nil)
		})
	replayFile(t, f, "shaft_elliptic", 2,
		func(x []float64) (float64, error) {
			return ShaftDiameterDeElliptic(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8])
		},
		func(x []float64) (Propagated, error) {
			return ShaftDiameterDeEllipticPropagate([9]float64(x), [9]float64{}, nil)
		})
	replayFile(t, f, "shaft_safety_goodman", 2,
		func(x []float64) (float64, error) {
			return ShaftSafetyFactorDeGoodman(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8])
		},
		func(x []float64) (Propagated, error) {
			return ShaftSafetyFactorDeGoodmanPropagate([9]float64(x), [9]float64{}, nil)
		})
	replayFile(t, f, "shaft_safety_elliptic", 2,
		func(x []float64) (float64, error) {
			return ShaftSafetyFactorDeElliptic(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], x[8])
		},
		func(x []float64) (Propagated, error) {
			return ShaftSafetyFactorDeEllipticPropagate([9]float64(x), [9]float64{}, nil)
		})
	replayFile(t, f, "gear_bending", 1,
		func(x []float64) (float64, error) { return GearToothBendingStress(x[0], x[1], x[2], x[3], x[4]) },
		func(x []float64) (Propagated, error) {
			return GearToothBendingStressPropagate([5]float64(x), [5]float64{}, nil)
		})
	replayFile(t, f, "gear_contact", 2,
		func(x []float64) (float64, error) {
			return GearToothContactStress(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
		},
		func(x []float64) (Propagated, error) {
			return GearToothContactStressPropagate([7]float64(x), [7]float64{}, nil)
		})
	replayFile(t, f, "elastic", 2,
		func(x []float64) (float64, error) { return ElasticCoefficient(x[0], x[1], x[2], x[3]) },
		func(x []float64) (Propagated, error) {
			return ElasticCoefficientPropagate([4]float64(x), [4]float64{}, nil)
		})
	replayFile(t, f, "bearing_load", 1,
		func(x []float64) (float64, error) {
			l, err := BearingEquivalentRadialLoad(x[0], x[1], x[2], x[3], x[4])
			return l.Load, err
		},
		func(x []float64) (Propagated, error) {
			return BearingEquivalentRadialLoadPropagate([5]float64(x), [5]float64{}, nil)
		})
	replayFile(t, f, "bearing_life", 3,
		func(x []float64) (float64, error) { return BearingL10Life(x[0], x[1], x[2]) },
		func(x []float64) (Propagated, error) {
			return BearingL10LifePropagate([3]float64(x), [3]float64{}, nil)
		})
	replayFile(t, f, "bearing_hours", 2,
		func(x []float64) (float64, error) { return BearingL10Hours(x[0], x[1], x[2], x[3]) },
		func(x []float64) (Propagated, error) {
			return BearingL10HoursPropagate([4]float64(x), [4]float64{}, nil)
		})
}

func TestDriveGivenNumbersAndUForms(t *testing.T) {
	g, _ := ShaftDiameterDeGoodman(100, 0, 0, 150, 200e6, 600e6, 1.8, 1.4, 2)
	close(t, "goodman", g, 0.0290476952254, 1e-11)
	n, _ := ShaftSafetyFactorDeGoodman(g, 100, 0, 0, 150, 200e6, 600e6, 1.8, 1.4)
	close(t, "round trip", n, 2, 1e-12)
	ze, _ := ElasticCoefficient(200e9, 0.3, 200e9, 0.3)
	close(t, "ze", ze, 187027.025779, 1e-10)
	s, _ := GearToothContactStress(1000, 0.02, 0.05, 0.1, 20*math.Pi/180, ze, 1)
	close(t, "contact", s, 571407905.107, 1e-11)

	p, _ := BearingEquivalentRadialLoad(1000, 10, 0.4, 1, 1.2)
	if !p.Floored || p.Load != 1200 {
		t.Errorf("floor: %+v", p)
	}
	p, _ = BearingEquivalentRadialLoad(1000, 500, 0.56, 1.5, 1)
	if p.Floored {
		t.Errorf("not floored: %+v", p)
	}
	close(t, "load", p.Load, 1310, 1e-14)
	u, err := BearingEquivalentRadialLoadU(Measured{1000, 10}, Measured{100, 1}, Exact(0.9), Exact(1), Exact(1))
	if err != nil || u.Warning == nil {
		t.Errorf("want the near-limit warning: %+v %v", u, err)
	}

	ds := DefaultSettings()
	l, _ := BearingL10LifeWith(ds, BearingBall, 5000, 1000)
	close(t, "ball", l, 125, 1e-13)
	l, _ = BearingL10LifeWith(ds, BearingRoller, 5000, 1000)
	close(t, "roller", l, 213.746993335, 1e-11)
	h, _ := BearingL10HoursWith(ds, BearingBall, 5000, 1000, 25)
	close(t, "hours", h, 125e6/3600/25, 1e-13)
	ds.BearingExponentRoller = Measured{4, 0.1}
	lu, err := BearingL10LifeWithU(ds, BearingRoller, Exact(2), Exact(1))
	if err != nil {
		t.Fatal(err)
	}
	close(t, "u", lu.StdDev, 16*math.Ln2*0.1, 1e-12)

	// the zero load pair gives a root of 0 and a derivative of 0
	pp, err := ShaftDiameterDeGoodmanPropagate([9]float64{0, 10, 0, 0, 200e6, 600e6, 1, 1, 2}, [9]float64{}, nil)
	if err != nil || pp.Output.Value <= 0 || pp.Gradient[0] != 0 {
		t.Errorf("zero pair: %+v %v", pp, err)
	}
}

func TestDriveInvalidInputs(t *testing.T) {
	nan := math.NaN()
	pa := 20 * math.Pi / 180
	_, e1 := ShaftDiameterDeGoodman(0, 0, 0, 0, 200e6, 600e6, 1, 1, 2)
	_, e2 := ShaftDiameterDeGoodman(1, 0, 0, 0, -1, 600e6, 1, 1, 2)
	_, e3 := ShaftDiameterDeElliptic(nan, 0, 0, 0, 200e6, 450e6, 1, 1, 2)
	_, e4 := ShaftSafetyFactorDeGoodman(0, 1, 0, 0, 0, 200e6, 600e6, 1, 1)
	_, e5 := ShaftSafetyFactorDeElliptic(0.01, 0, 0, 0, 0, 200e6, 450e6, 1, 1)
	_, e6 := GearToothBendingStress(1, 0, 1, 1, 1)
	_, e7 := GearToothContactStress(1000, 0.02, 0.05, -0.04, pa, 187e3, 1)
	_, e8 := GearToothContactStress(1000, 0.02, 0.05, 0.1, 0, 187e3, 1)
	_, e9 := ElasticCoefficient(1e9, 0.6, 1e9, 0.3)
	_, e10 := BearingEquivalentRadialLoad(-1, 0, 1, 1, 1)
	_, e11 := BearingL10Life(0, 1, 3)
	_, e12 := BearingL10Hours(1, 1, 3, 0)
	bad := DefaultSettings()
	bad.BearingExponentBall = Measured{2, 0}
	_, e13 := BearingExponent(bad, BearingBall)
	_, e14 := BearingL10LifeWith(bad, BearingBall, 1, 1)
	_, e15 := BearingL10HoursWith(bad, BearingBall, 1, 1, 1)
	_, e16 := BearingL10LifeWithU(bad, BearingBall, Exact(1), Exact(1))
	for i, c := range []struct {
		err  error
		kind error
		arg  string
	}{
		{e1, ErrOutOfRange, "loads"}, {e2, ErrOutOfRange, "se"}, {e3, ErrNotFinite, "ma"},
		{e4, ErrOutOfRange, "d"}, {e5, ErrOutOfRange, "loads"}, {e6, ErrOutOfRange, "b"},
		{e7, ErrOutOfRange, "d2"}, {e8, ErrOutOfRange, "pressure_angle"}, {e9, ErrOutOfRange, "nu1"},
		{e10, ErrOutOfRange, "fr"}, {e11, ErrOutOfRange, "c10"}, {e12, ErrOutOfRange, "speed"},
		{e13, ErrBadSetting, "bearing_exponent_ball"}, {e14, ErrBadSetting, "bearing_exponent_ball"},
		{e15, ErrBadSetting, "bearing_exponent_ball"}, {e16, ErrBadSetting, "bearing_exponent_ball"},
	} {
		var e *Error
		if !errors.Is(c.err, c.kind) || !errors.As(c.err, &e) || e.Argument != c.arg {
			t.Errorf("case %d: want %v %s, got %v", i, c.kind, c.arg, c.err)
		}
	}
}
