package machdesign

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

func jointReplay1(t *testing.T, prefix string, plain func(x []float64) (float64, error), prop func(x []float64) (Propagated, error)) {
	t.Helper()
	for _, r := range rows2(t, prefix) {
		v, err := plain(r.X)
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := prop(r.X)
		if err != nil {
			t.Fatal(err)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
}

func TestJointNeutralRadiusReplay(t *testing.T) {
	jointReplay1(t, "rect_rn", func(x []float64) (float64, error) { return NeutralRadiusRectangle(x[0], x[1]) },
		func(x []float64) (Propagated, error) {
			return NeutralRadiusRectanglePropagate([2]float64(x), [2]float64{}, nil)
		})
	jointReplay1(t, "circle_rn", func(x []float64) (float64, error) { return NeutralRadiusCircle(x[0], x[1]) },
		func(x []float64) (Propagated, error) {
			return NeutralRadiusCirclePropagate([2]float64(x), [2]float64{}, nil)
		})
	jointReplay1(t, "trap_rn", func(x []float64) (float64, error) { return NeutralRadiusTrapezoid(x[0], x[1], x[2], x[3]) },
		func(x []float64) (Propagated, error) {
			return NeutralRadiusTrapezoidPropagate([4]float64(x), [4]float64{}, nil)
		})
	jointReplay1(t, "t_rn", func(x []float64) (float64, error) { return NeutralRadiusTSection(x[0], x[1], x[2], x[3], x[4]) },
		func(x []float64) (Propagated, error) {
			return NeutralRadiusTSectionPropagate([5]float64(x), [5]float64{}, nil)
		})
	jointReplay1(t, "rect_e", func(x []float64) (float64, error) { return CurvedBeamEccentricityRectangle(x[0], x[1]) },
		func(x []float64) (Propagated, error) {
			return CurvedBeamEccentricityRectanglePropagate([2]float64(x), [2]float64{}, nil)
		})
	jointReplay1(t, "circle_e", func(x []float64) (float64, error) { return CurvedBeamEccentricityCircle(x[0], x[1]) },
		func(x []float64) (Propagated, error) {
			return CurvedBeamEccentricityCirclePropagate([2]float64(x), [2]float64{}, nil)
		})
	rect, err := NeutralRadiusRectangle(0.05, 0.02)
	if err != nil {
		t.Fatal(err)
	}
	close(t, "task value", rect, 0.0594402682398, 1e-11)
	trap, _ := NeutralRadiusTrapezoid(0.05, 0.02, 0.01, 0.01)
	close(t, "trapezoid is rectangle", trap, rect, 1e-13)
	u, err := NeutralRadiusRectangleU(mustMeasured(t, 0.05), mustMeasured(t, 0.02))
	if err != nil || u.Value != rect || u.StdDev <= 0 {
		t.Errorf("U form: %v %v", u, err)
	}
}

func mustMeasured(t *testing.T, v float64) Measured {
	t.Helper()
	m, err := NewMeasured(v, 0.01*v)
	if err != nil {
		t.Fatal(err)
	}
	return m
}

func rows2(t *testing.T, prefix string) []fixture.Row {
	t.Helper()
	r, err := fixture.Rows("mach_joint.tsv", prefix)
	if err != nil {
		t.Fatal(err)
	}
	if len(r) == 0 {
		t.Fatalf("no fixture rows for %s", prefix)
	}
	return r
}

func TestJointCurvedBeamReplay(t *testing.T) {
	for _, c := range []struct {
		prefix string
		pick   func(CurvedBeamStressResult) float64
		grad   func(CurvedBeamStressResultPropagated) []float64
	}{
		{"curved_inner", func(r CurvedBeamStressResult) float64 { return r.Inner }, func(p CurvedBeamStressResultPropagated) []float64 { return p.Inner.Gradient }},
		{"curved_outer", func(r CurvedBeamStressResult) float64 { return r.Outer }, func(p CurvedBeamStressResultPropagated) []float64 { return p.Outer.Gradient }},
	} {
		for _, r := range rows2(t, c.prefix) {
			x := r.X
			s, err := CurvedBeamStress(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
			if err != nil {
				t.Fatal(err)
			}
			close(t, r.Name, c.pick(s), r.Value, 1e-12)
			p, err := CurvedBeamStressPropagate([7]float64(x), [7]float64{}, nil)
			if err != nil {
				t.Fatal(err)
			}
			checkGrad(t, r.Name, c.grad(p), r.Grad)
		}
	}
	// A large radius gives M c / I at both fibres; an axial force adds F / A.
	b, h, ri, mom := 0.02, 0.02, 1000.0, 100.0
	e, _ := CurvedBeamEccentricityRectangle(ri, h)
	s, _ := CurvedBeamStress(mom, 0, b*h, ri+h/2, e, ri, ri+h)
	flex := 6 * mom / (b * h * h)
	close(t, "inner", s.Inner, flex, 2e-3)
	close(t, "outer", s.Outer, -flex, 2e-3)
	f, _ := CurvedBeamStress(mom, 40, b*h, ri+h/2, e, ri, ri+h)
	close(t, "axial", f.Inner-s.Inner, 40/(b*h), 1e-9)
	u, err := CurvedBeamStressU(mustMeasured(t, mom), Exact(0), mustMeasured(t, b*h), Exact(ri+h/2), Exact(e), Exact(ri), Exact(ri+h))
	if err != nil || u.Inner.Value != s.Inner || u.Inner.StdDev <= 0 {
		t.Errorf("U form: %v %v", u, err)
	}
}

func TestJointFitReplay(t *testing.T) {
	for _, r := range rows2(t, "fit_p") {
		x := r.X
		v, err := InterferenceFitPressure(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := InterferenceFitPressurePropagate([8]float64(x), [8]float64{}, nil)
		if err != nil {
			t.Fatal(err)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
	for i, prefix := range []string{"fit_s0", "fit_s1", "fit_s2", "fit_s3", "fit_s4"} {
		for _, r := range rows2(t, prefix) {
			x := r.X
			s, err := InterferenceFitStresses(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
			if err != nil {
				t.Fatal(err)
			}
			p, err := InterferenceFitStressesPropagate([8]float64(x), [8]float64{}, nil)
			if err != nil {
				t.Fatal(err)
			}
			vals := []float64{s.Pressure, s.HubContactHoop, s.HubOuterHoop, s.ShaftContactHoop, s.ShaftBoreHoop}
			grads := [][]float64{p.Pressure.Gradient, p.HubContactHoop.Gradient, p.HubOuterHoop.Gradient, p.ShaftContactHoop.Gradient, p.ShaftBoreHoop.Gradient}
			close(t, r.Name, vals[i], r.Value, 1e-12)
			checkGrad(t, r.Name, grads[i], r.Grad)
		}
	}
	for i, prefix := range []string{"cap0", "cap1"} {
		for _, r := range rows2(t, prefix) {
			x := r.X
			c, err := InterferenceFitCapacity(x[0], x[1], x[2], x[3])
			if err != nil {
				t.Fatal(err)
			}
			p, err := InterferenceFitCapacityPropagate([4]float64(x), [4]float64{}, nil)
			if err != nil {
				t.Fatal(err)
			}
			vals := []float64{c.AxialForce, c.Torque}
			grads := [][]float64{p.AxialForce.Gradient, p.Torque.Gradient}
			close(t, r.Name, vals[i], r.Value, 1e-12)
			checkGrad(t, r.Name, grads[i], r.Grad)
		}
	}
	v, _ := InterferenceFitPressure(20e-6, 0.025, 0, 0.05, 200e9, 0.3, 200e9, 0.3)
	close(t, "solid shaft", v, 60e6, 1e-12)
	u, err := InterferenceFitStressesU(mustMeasured(t, 20e-6), Exact(0.025), Exact(0), Exact(0.05), Exact(200e9), Exact(0.3), Exact(200e9), Exact(0.3))
	if err != nil || u.Pressure.StdDev <= 0 {
		t.Errorf("U form: %v %v", u, err)
	}
}

func TestJointScrewAndClutchReplay(t *testing.T) {
	jointReplay1(t, "screw_raise", func(x []float64) (float64, error) {
		return PowerScrewRaiseTorque(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
	}, func(x []float64) (Propagated, error) {
		return PowerScrewRaiseTorquePropagate([7]float64(x), [7]float64{}, nil)
	})
	jointReplay1(t, "screw_lower", func(x []float64) (float64, error) {
		return PowerScrewLowerTorque(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
	}, func(x []float64) (Propagated, error) {
		return PowerScrewLowerTorquePropagate([7]float64(x), [7]float64{}, nil)
	})
	jointReplay1(t, "screw_eff", func(x []float64) (float64, error) { return PowerScrewEfficiency(x[0], x[1], x[2]) },
		func(x []float64) (Propagated, error) {
			return PowerScrewEfficiencyPropagate([3]float64(x), [3]float64{}, nil)
		})
	jointReplay1(t, "clutch_wear", func(x []float64) (float64, error) { return ClutchTorqueUniformWear(x[0], x[1], x[2], x[3], x[4]) },
		func(x []float64) (Propagated, error) {
			return ClutchTorqueUniformWearPropagate([5]float64(x), [5]float64{}, nil)
		})
	jointReplay1(t, "clutch_pressure", func(x []float64) (float64, error) {
		return ClutchTorqueUniformPressure(x[0], x[1], x[2], x[3], x[4])
	}, func(x []float64) (Propagated, error) {
		return ClutchTorqueUniformPressurePropagate([5]float64(x), [5]float64{}, nil)
	})
	for _, r := range rows2(t, "clutch_pressure_equal") {
		v, err := ClutchTorqueUniformPressure(r.X[0], r.X[1], r.X[2], r.X[3], r.X[4])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-13)
	}
	al := 14.5 * math.Pi / 180
	v, _ := PowerScrewRaiseTorque(5000, 0.023, 0.004, 0.12, al, 0, 0)
	close(t, "raise", v, 10.3813430722, 1e-11)
	if ok, err := PowerScrewSelfLocking(0.023, 0.004, 0.12, al); err != nil || !ok {
		t.Errorf("self locking: %v %v", ok, err)
	}
	if ok, err := PowerScrewSelfLocking(0.03, 0.006, 0.05, 0); err != nil || ok {
		t.Errorf("overhauling screw: %v %v", ok, err)
	}
	if l, _ := PowerScrewLowerTorque(3000, 0.03, 0.006, 0.05, 0, 0, 0); l >= 0 {
		t.Errorf("lowering torque %v", l)
	}
	w, _ := ClutchTorqueUniformWear(2, 0.3, 1000, 0.05, 0.1)
	close(t, "wear", w, 45, 1e-13)
	pr, _ := ClutchTorqueUniformPressure(2, 0.3, 1000, 0.05, 0.1)
	close(t, "pressure", pr, 46.6666666667, 1e-11)
	// A correlation of r_i and r_o: the standard deviation follows the gradient.
	corr := [][]float64{{1, 0, 0, 0, 0}, {0, 1, 0, 0, 0}, {0, 0, 1, 0, 0}, {0, 0, 0, 1, 0.8}, {0, 0, 0, 0.8, 1}}
	p, err := ClutchTorqueUniformPressurePropagate([5]float64{2, 0.3, 1000, 0.05, 0.1}, [5]float64{0, 0, 0, 0.0025, 0.005}, corr)
	if err != nil {
		t.Fatal(err)
	}
	g := p.Gradient
	want := math.Sqrt(g[3]*g[3]*0.0025*0.0025 + g[4]*g[4]*0.005*0.005 + 2*0.8*g[3]*g[4]*0.0025*0.005)
	close(t, "correlated std dev", p.Output.StdDev, want, 1e-12)
	if _, err := PowerScrewEfficiencyU(mustMeasured(t, 1), mustMeasured(t, 0.1), mustMeasured(t, 0)); !errors.Is(err, ErrOutOfRange) {
		t.Error("U form plain error")
	}
}

func TestJointWeldReplay(t *testing.T) {
	weldRow := func(x []float64) ([]Weld, [3]float64, [2]float64, float64) {
		var w []Weld
		for i := 6; i+5 <= len(x); i += 5 {
			w = append(w, Weld{x[i], x[i+1], x[i+2], x[i+3], x[i+4]})
		}
		return w, [3]float64{x[0], x[1], x[2]}, [2]float64{x[3], x[4]}, x[5]
	}
	for _, r := range rows2(t, "weld") {
		w, f, m, tq := weldRow(r.X)
		s, err := FilletWeldGroupStress(w, f, m, tq)
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, s.MaxStress, r.Value, 1e-11)
	}
	r0 := rows2(t, "weld")[0]
	w, f, m, tq := weldRow(r0.X)
	s, _ := FilletWeldGroupStress(w, f, m, tq)
	close(t, "cx", s.CentroidX, 0.05, 1e-12)
	close(t, "cy", s.CentroidY, 0.05, 1e-12)
	close(t, "torsion", s.MaxStress, tq*math.Sqrt2*0.05/(s.IXX+s.IYY), 1e-12)
	one := []Weld{{0, 0, 0.1, 0, 0.006}}
	o, _ := FilletWeldGroupStress(one, [3]float64{0, 1000, 0}, [2]float64{}, 0)
	close(t, "one weld", o.MaxStress, 1000*math.Sqrt2/(0.006*0.1), 1e-12)
}

func TestJointInvalidInputs(t *testing.T) {
	nan := math.NaN()
	_, w1 := FilletWeldGroupStress(nil, [3]float64{}, [2]float64{}, 0)
	_, w2 := FilletWeldGroupStress([]Weld{{0, 0, 0, 0, 0.006}}, [3]float64{1, 0, 0}, [2]float64{}, 0)
	_, w3 := FilletWeldGroupStress([]Weld{{0, 0, 0.1, 0, 0}}, [3]float64{1, 0, 0}, [2]float64{}, 0)
	_, w4 := FilletWeldGroupStress([]Weld{{0, 0, 0.1, 0, 0.006}}, [3]float64{}, [2]float64{5, 0}, 0)
	_, w5 := FilletWeldGroupStress([]Weld{{0, 0, 0.1, 0, 0.006}}, [3]float64{nan, 0, 0}, [2]float64{}, 0)
	_, c1 := CurvedBeamStress(1, 0, 1e-4, 0.06, 0.07, 0.05, 0.07)
	_, c2 := CurvedBeamStress(1, 0, 1e-4, 0.06, 0.001, 0.07, 0.05)
	_, c3 := CurvedBeamStress(nan, 0, 1e-4, 0.06, 0.001, 0.05, 0.07)
	_, n1 := NeutralRadiusRectangle(0, 0.02)
	_, n2 := NeutralRadiusCircle(0.05, 0.05)
	_, n3 := NeutralRadiusTrapezoid(0.05, 0.02, 0, 0)
	_, n4 := NeutralRadiusTSection(0.05, 0.03, 0, 0.01, 0.04)
	_, e1 := CurvedBeamEccentricityRectangle(0.05, nan)
	_, e2 := CurvedBeamEccentricityCircle(0.05, 0.06)
	d := [8]float64{20e-6, 0.025, 0, 0.05, 200e9, 0.3, 200e9, 0.3}
	fit := func(i int, v float64) [8]float64 { x := d; x[i] = v; return x }
	call := func(x [8]float64) error {
		_, err := InterferenceFitPressure(x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7])
		return err
	}
	_, s1 := InterferenceFitStresses(20e-6, 0.025, 0.025, 0.05, 200e9, 0.3, 200e9, 0.3)
	_, k1 := InterferenceFitCapacity(60e6, -0.1, 0.025, 0.04)
	_, r1 := PowerScrewRaiseTorque(1000, 0.01, 0.5, 20, 0, 0, 0)
	_, r2 := PowerScrewRaiseTorque(1000, 0.01, 0.002, 0.1, 1.6, 0, 0)
	_, r3 := PowerScrewLowerTorque(0, 0.01, 0.002, 0.1, 0, 0, 0)
	_, r4 := PowerScrewEfficiency(1, 0.1, 0)
	_, r5 := PowerScrewSelfLocking(0.01, 0.002, -1, 0)
	_, u1 := ClutchTorqueUniformWear(2, 0.3, 1000, 0.1, 0.05)
	_, u2 := ClutchTorqueUniformPressure(0, 0.3, 1000, 0.05, 0.1)
	for _, b := range []struct {
		name string
		err  error
		kind error
		arg  string
	}{
		{"weld empty", w1, ErrOutOfRange, "welds"}, {"weld length", w2, ErrOutOfRange, "length"},
		{"weld leg", w3, ErrOutOfRange, "leg"}, {"weld line", w4, ErrOutOfRange, "moment"},
		{"weld nan", w5, ErrNotFinite, "fx"},
		{"curved r_o", c1, ErrOutOfRange, "r_o"}, {"curved e", c2, ErrOutOfRange, "r_o"},
		{"curved nan", c3, ErrNotFinite, "moment"},
		{"rn rect", n1, ErrOutOfRange, "r_i"}, {"rn circle", n2, ErrOutOfRange, "radius"},
		{"rn trap", n3, ErrOutOfRange, "b_i"}, {"rn t", n4, ErrOutOfRange, "flange_thickness"},
		{"e rect", e1, ErrNotFinite, "h"}, {"e circle", e2, ErrOutOfRange, "radius"},
		{"fit r_i", call(fit(1, 0.0)), ErrOutOfRange, "r"},
		{"fit nu", call(fit(5, 0.7)), ErrOutOfRange, "nu_i"}, {"fit r_o", call(fit(3, 0.02)), ErrOutOfRange, "r_o"},
		{"fit stresses", s1, ErrOutOfRange, "r_i"}, {"capacity", k1, ErrOutOfRange, "mu"},
		{"raise mu", r1, ErrOutOfRange, "mu"}, {"raise alpha", r2, ErrOutOfRange, "alpha"},
		{"lower force", r3, ErrOutOfRange, "force"}, {"efficiency", r4, ErrOutOfRange, "torque"},
		{"self locking", r5, ErrOutOfRange, "mu"},
		{"wear", u1, ErrOutOfRange, "r_i"}, {"pressure", u2, ErrOutOfRange, "faces"},
	} {
		var e *Error
		if !errors.Is(b.err, b.kind) || !errors.As(b.err, &e) || e.Argument != b.arg {
			t.Errorf("%s: %v", b.name, b.err)
		}
	}
	if _, err := PowerScrewEfficiencyPropagate([3]float64{1, 0.1, 1}, [3]float64{-1, 0, 0}, nil); !errors.Is(err, ErrBadStdDev) {
		t.Error("negative std dev")
	}
	r := [][]float64{{1, 0.5}, {0.4, 1}}
	if _, err := NeutralRadiusRectanglePropagate([2]float64{0.05, 0.02}, [2]float64{}, r); !errors.Is(err, ErrBadCorrelation) {
		t.Error("bad correlation")
	}
}
