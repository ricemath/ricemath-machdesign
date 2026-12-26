package machdesign

import (
	"errors"
	"math"
	"testing"
)

func diameter(x float64) *float64 {
	if math.IsInf(x, 1) {
		return nil
	}
	return &x
}

func TestHertzSphereReplay(t *testing.T) {
	a, p, ap := rows(t, "hertz_sphere_a"), rows(t, "hertz_sphere_p"), rows(t, "hertz_sphere_approach")
	if len(a) != len(p) || len(a) != len(ap) {
		t.Fatal("the fixture files have different row counts")
	}
	for i, r := range a {
		x := r.X
		h, err := HertzSphereContact(x[0], x[1], x[2], diameter(x[3]), x[4], x[5], diameter(x[6]))
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, h.A, r.Value, 1e-12)
		close(t, p[i].Name, h.PMax, p[i].Value, 1e-12)
		close(t, ap[i].Name, h.Approach, ap[i].Value, 1e-12)
	}
}

func TestHertzCylinderReplay(t *testing.T) {
	b, p := rows(t, "hertz_cylinder_b"), rows(t, "hertz_cylinder_p")
	if len(b) != len(p) {
		t.Fatal("the fixture files have different row counts")
	}
	for i, r := range b {
		x := r.X
		h, err := HertzCylinderContact(x[0], x[1], x[2], diameter(x[3]), x[4], x[5], diameter(x[6]), x[7])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, h.B, r.Value, 1e-12)
		close(t, p[i].Name, h.PMax, p[i].Value, 1e-12)
	}
}

func TestHertzInvalidInputs(t *testing.T) {
	d, zero, nan := 0.02, 0.0, math.NaN()
	_, e1 := HertzSphereContact(0, 200e9, 0.3, &d, 200e9, 0.3, &d)
	_, e2 := HertzSphereContact(1000, 200e9, 0.7, &d, 200e9, 0.3, &d)
	_, e3 := HertzSphereContact(1000, 200e9, 0.3, &zero, 200e9, 0.3, &d)
	_, e4 := HertzSphereContact(1000, 200e9, 0.3, nil, 200e9, 0.3, nil)
	_, e5 := HertzSphereContact(1000, 200e9, 0.3, &nan, 200e9, 0.3, &d)
	_, e6 := HertzCylinderContact(1000, 200e9, 0.3, &d, 200e9, 0.3, &d, 0)
	for _, c := range []struct {
		err  error
		kind error
		arg  string
	}{
		{e1, ErrOutOfRange, "force"}, {e2, ErrOutOfRange, "nu1"}, {e3, ErrOutOfRange, "d1"},
		{e4, ErrOutOfRange, "d1"}, {e5, ErrNotFinite, "d1"}, {e6, ErrOutOfRange, "length"},
	} {
		var e *Error
		if !errors.Is(c.err, c.kind) || !errors.As(c.err, &e) || e.Argument != c.arg {
			t.Errorf("want %v %s, got %v", c.kind, c.arg, c.err)
		}
	}
}
