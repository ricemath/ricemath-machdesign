package machdesign

import (
	"errors"
	"math"
	"testing"
)

func argOf(err error) string {
	var e *Error
	if errors.As(err, &e) {
		return e.Argument
	}
	return ""
}

func TestBoltStiffnessAndTorqueReplay(t *testing.T) {
	for _, r := range rows(t, "bolt_stiffness") {
		v, err := BoltStiffness(r.X[0], r.X[1], r.X[2], r.X[3], r.X[4])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := BoltStiffnessPropagate([5]float64(r.X), [5]float64{}, nil)
		if err != nil {
			t.Fatal(err)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
	for _, r := range rows(t, "bolt_torque") {
		v, err := BoltTorque(r.X[0], r.X[1], r.X[2])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Value, 1e-12)
		p, err := BoltTorquePropagate([3]float64(r.X), [3]float64{}, nil)
		if err != nil {
			t.Fatal(err)
		}
		checkGrad(t, r.Name, p.Gradient, r.Grad)
	}
}

func layersOf(x []float64) []Layer {
	n := (len(x) - 2) / 2
	out := make([]Layer, n)
	for i := range out {
		out[i] = Layer{x[2+i], x[2+n+i]}
	}
	return out
}

func TestClampedMemberReplay(t *testing.T) {
	data := rows(t, "clamped")
	if len(data) != 3 {
		t.Fatalf("%d clamped rows", len(data))
	}
	for _, r := range data {
		layers := layersOf(r.X)
		n := len(layers)
		km, err := ClampedMemberStiffness(r.X[0], r.X[1], layers)
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, km, r.Value, 1e-12)
		var vals, sd [ClampedInputs]float64
		for i := range vals {
			vals[i] = 1
		}
		vals[0], vals[1] = r.X[0], r.X[1]
		for i, l := range layers {
			vals[2+i], vals[2+MaxLayers+i] = l.Thickness, l.E
		}
		p, err := ClampedMemberStiffnessPropagate(DefaultSettings(), n, vals, sd, nil)
		if err != nil {
			t.Fatal(err)
		}
		// fixture order: d, dw, t0.., e0..; library order: d, dw, t0..t7, e0..e7
		mapped := []float64{p.Gradient[0], p.Gradient[1]}
		for i := 0; i < n; i++ {
			mapped = append(mapped, p.Gradient[2+i])
		}
		for i := 0; i < n; i++ {
			mapped = append(mapped, p.Gradient[2+MaxLayers+i])
		}
		checkGrad(t, r.Name, mapped, r.Grad)
	}
}

func TestClampedMemberSettingsAndUncertainty(t *testing.T) {
	l := []Layer{{0.02, 200e9}}
	base, err := ClampedMemberStiffness(0.01, 0.015, l)
	if err != nil {
		t.Fatal(err)
	}
	whole, _ := ClampedMemberStiffness(0.01, 0.015, []Layer{{0.03, 200e9}})
	cut, _ := ClampedMemberStiffness(0.01, 0.015, []Layer{{0.01, 200e9}, {0.01, 200e9}, {0.01, 200e9}})
	close(t, "cut layers", cut, whole, 1e-12)
	s := DefaultSettings()
	s.ConeHalfAngle = Exact(0.7)
	wide, err := ClampedMemberStiffnessWith(s, 0.01, 0.015, l)
	if err != nil || wide == base {
		t.Errorf("a wider cone must change the stiffness: %v %v %v", wide, base, err)
	}
	s.ConeHalfAngle = Exact(1.2)
	if _, err := ClampedMemberStiffnessWith(s, 0.01, 0.015, l); !errors.Is(err, ErrBadSetting) || argOf(err) != "cone_half_angle" {
		t.Errorf("setting out of range: %v", err)
	}
	m := func(x float64) Measured { return Exact(x) }
	u0, err := ClampedMemberStiffnessU(DefaultSettings(), m(0.01), m(0.015), []MeasuredLayer{{m(0.02), m(200e9)}})
	if err != nil || u0.StdDev != 0 {
		t.Errorf("exact inputs: %v %v", u0, err)
	}
	e, _ := NewMeasured(200e9, 2e9)
	u1, err := ClampedMemberStiffnessU(DefaultSettings(), m(0.01), m(0.015), []MeasuredLayer{{m(0.02), e}})
	if err != nil || u1.StdDev <= 0 {
		t.Errorf("std dev of e: %v %v", u1, err)
	}
	close(t, "u value", u1.Value, base, 1e-15)
}

func TestBoltedJointReplay(t *testing.T) {
	names := []string{"bolted_joint_c", "bolted_joint_sep", "bolted_joint_stress", "bolted_joint_proof", "bolted_joint_load"}
	x := rows(t, names[0])[0].X
	j, err := BoltedJoint(x[0], x[1], x[2], x[3], x[4], x[5], 2)
	if err != nil {
		t.Fatal(err)
	}
	r, err := BoltedJointPropagate(2, [6]float64(x), [6]float64{}, nil)
	if err != nil {
		t.Fatal(err)
	}
	got := []struct {
		v float64
		g []float64
	}{{j.C, r.C.Gradient}, {j.SeparationFactor, r.SeparationFactor.Gradient}, {j.BoltStress, r.BoltStress.Gradient},
		{j.ProofFactor, r.ProofFactor.Gradient}, {j.LoadFactor, r.LoadFactor.Gradient}}
	for k, n := range names {
		row := rows(t, n)[0]
		close(t, n, got[k].v, row.Value, 1e-12)
		checkGrad(t, n, got[k].g, row.Grad)
	}
	// The load of 2 bolts is half for each bolt.
	a, _ := BoltedJoint(1e9, 3e9, 1e4, 4e3, 1e-4, 6e8, 2)
	b, _ := BoltedJoint(1e9, 3e9, 1e4, 2e3, 1e-4, 6e8, 1)
	if a != b {
		t.Errorf("%v vs %v", a, b)
	}
	// No outside load: the factors are infinite and there is no uncertainty.
	j0, err := BoltedJoint(1e9, 3e9, 1e4, 0, 1e-4, 6e8, 1)
	if err != nil || !math.IsInf(j0.SeparationFactor, 1) || !math.IsInf(j0.LoadFactor, 1) {
		t.Errorf("no load: %v %v", j0, err)
	}
	if _, err := BoltedJointPropagate(1, [6]float64{1e9, 3e9, 1e4, 0, 1e-4, 6e8}, [6]float64{}, nil); !errors.Is(err, ErrUnavailable) {
		t.Errorf("no load uncertainty: %v", err)
	}
	f, _ := NewMeasured(1e4, 100)
	u, err := BoltedJointU(Exact(1e9), Exact(3e9), f, Exact(4e3), Exact(1e-4), Exact(6e8), 2)
	if err != nil || u.BoltStress.StdDev <= 0 {
		t.Errorf("U form: %v %v", u, err)
	}
}

func TestBoltInvalidInputs(t *testing.T) {
	nan := math.NaN()
	l := []Layer{{0.01, 1e11}}
	_, e1 := BoltStiffness(1, 1, 1, 0, 0)
	_, e2 := BoltStiffness(nan, 1, 1, 1, 1)
	_, e3 := BoltTorque(0, 1, 1)
	_, e4 := ClampedMemberStiffness(0.01, 0.01, l)
	_, e5 := ClampedMemberStiffness(0.01, 0.015, nil)
	_, e6 := ClampedMemberStiffness(0.01, 0.015, []Layer{{-0.01, 1e11}})
	_, e7 := BoltedJoint(1e9, 3e9, -1, 1, 1e-4, 6e8, 1)
	_, e8 := BoltedJoint(1e9, 3e9, 1e4, 1, 1e-4, 6e8, 0)
	_, e9 := BoltTorqueU(Exact(1), Exact(1), Exact(-1))
	for i, c := range []struct {
		err  error
		kind error
		arg  string
	}{
		{e1, ErrOutOfRange, "l_t"}, {e2, ErrNotFinite, "ad"}, {e3, ErrOutOfRange, "k"},
		{e4, ErrOutOfRange, "d_w"}, {e5, ErrOutOfRange, "layers"}, {e6, ErrOutOfRange, "thickness"},
		{e7, ErrOutOfRange, "fi"}, {e8, ErrOutOfRange, "p"}, {e9, ErrOutOfRange, "force"},
	} {
		if !errors.Is(c.err, c.kind) || argOf(c.err) != c.arg {
			t.Errorf("case %d: %v", i, c.err)
		}
	}
}
