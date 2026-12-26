package machdesign_test

import (
	"errors"
	"math"
	"testing"

	md "github.com/ricemath/ricemath-machdesign/go"
	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

// TestReplayContact replays the Hertz rows of the reference data (values and gradients).
func TestReplayContact(t *testing.T) {
	rows, err := fixture.Load("mach_cbs.tsv")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, r := range rows {
		var want float64
		var grad []float64
		switch r.Name {
		case "hertz_sphere_a", "hertz_sphere_p", "hertz_sphere_approach":
			v, s := r.Inputs, make([]float64, len(r.Inputs))
			p, err := md.HertzSphereContactPropagate(v, s, nil)
			if err != nil {
				t.Fatal(err)
			}
			pl, err := md.HertzSphereContact(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
			if err != nil {
				t.Fatal(err)
			}
			switch r.Name {
			case "hertz_sphere_a":
				want, grad = pl.A, p.A.Gradient
			case "hertz_sphere_p":
				want, grad = pl.PMax, p.PMax.Gradient
			default:
				want, grad = pl.Approach, p.Approach.Gradient
			}
		case "hertz_cylinder_b", "hertz_cylinder_p":
			v, s := r.Inputs, make([]float64, len(r.Inputs))
			p, err := md.HertzCylinderContactPropagate(v, s, nil)
			if err != nil {
				t.Fatal(err)
			}
			pl, err := md.HertzCylinderContact(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
			if err != nil {
				t.Fatal(err)
			}
			if r.Name == "hertz_cylinder_b" {
				want, grad = pl.B, p.B.Gradient
			} else {
				want, grad = pl.PMax, p.PMax.Gradient
			}
		default:
			continue
		}
		n++
		if !near(want, r.Result) {
			t.Errorf("%s %v: got %v want %v", r.Name, r.Inputs, want, r.Result)
		}
		for i, g := range r.Grad {
			if math.Abs(grad[i]-g) > 1e-9*math.Max(math.Abs(g), 1e-300)+1e-300 {
				t.Errorf("%s gradient %d: got %v want %v", r.Name, i, grad[i], g)
			}
		}
	}
	if n == 0 {
		t.Fatal("no contact rows found in the reference data")
	}
}

func TestContactInvalid(t *testing.T) {
	_, e1 := md.HertzSphereContact(0, 2e11, 0.3, 0.02, 2e11, 0.3, 0.02)
	_, e2 := md.HertzSphereContact(1000, 2e11, 0.6, 0.02, 2e11, 0.3, 0.02)
	_, e3 := md.HertzSphereContact(1000, 2e11, 0.3, md.Flat, 2e11, 0.3, md.Flat)
	_, e4 := md.HertzCylinderContact(1000, 2e11, 0.3, 0.02, 2e11, 0.3, 0.02, 0)
	_, e5 := md.HertzSphereContact(math.NaN(), 2e11, 0.3, 0.02, 2e11, 0.3, 0.02)
	for _, c := range []struct {
		err  error
		kind error
		name string
	}{{e1, md.ErrOutOfRange, "force"}, {e2, md.ErrOutOfRange, "nu1"}, {e3, md.ErrOutOfRange, "d1"},
		{e4, md.ErrOutOfRange, "length"}, {e5, md.ErrNotFinite, "force"}} {
		var e *md.Error
		if !errors.Is(c.err, c.kind) || !errors.As(c.err, &e) || e.Name != c.name {
			t.Errorf("%s: wrong error %v", c.name, c.err)
		}
	}
}

func TestContactUncertain(t *testing.T) {
	d := md.Measured{Value: 0.02, StdDev: 1e-4}
	h, err := md.HertzSphereContactU(md.Exact(1000), md.Exact(2e11), md.Exact(0.3), &d, md.Exact(2e11), md.Exact(0.3), nil)
	if err != nil || h.A.StdDev <= 0 {
		t.Fatalf("got %v %v", h, err)
	}
	c, err := md.HertzCylinderContactU(md.Exact(5000), md.Exact(2e11), md.Exact(0.3), &d, md.Exact(2e11), md.Exact(0.3), &d, d)
	if err != nil || c.B.StdDev <= 0 {
		t.Fatalf("got %v %v", c, err)
	}
}
