package machdesign_test

import (
	"errors"
	"math"
	"testing"

	md "github.com/ricemath/ricemath-machdesign/go"
	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

// TestReplayBolt replays the bolt, torque and bolted joint rows of the reference data.
func TestReplayBolt(t *testing.T) {
	rows, err := fixture.Load("mach_cbs.tsv")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, r := range rows {
		v := r.Inputs
		s := make([]float64, len(v))
		var got float64
		var grad []float64
		switch r.Name {
		case "bolt_stiffness":
			got, err = md.BoltStiffness(v[0], v[1], v[2], v[3], v[4])
			p, _ := md.BoltStiffnessPropagate(v, s, nil)
			grad = p.Gradient
		case "bolt_torque":
			got, err = md.BoltTorque(v[0], v[1], v[2])
			p, _ := md.BoltTorquePropagate(v, s, nil)
			grad = p.Gradient
		case "bolted_joint_c", "bolted_joint_sep", "bolted_joint_stress", "bolted_joint_proof", "bolted_joint_load":
			var j md.BoltedJointResult[float64]
			j, err = md.BoltedJoint(v[0], v[1], v[2], v[3], v[4], v[5], 2)
			pj, _ := md.BoltedJointPropagate(2, v, s, nil)
			pick := map[string]struct {
				val float64
				p   md.Propagated
			}{
				"bolted_joint_c":      {j.C, pj.C},
				"bolted_joint_sep":    {j.SeparationFactor, pj.SeparationFactor},
				"bolted_joint_stress": {j.BoltStress, pj.BoltStress},
				"bolted_joint_proof":  {j.ProofFactor, pj.ProofFactor},
				"bolted_joint_load":   {j.LoadFactor, pj.LoadFactor},
			}[r.Name]
			got, grad = pick.val, pick.p.Gradient
		default:
			continue
		}
		n++
		if err != nil || !near(got, r.Result) {
			t.Errorf("%s: got %v, %v want %v", r.Name, got, err, r.Result)
		}
		scale := 0.0
		for _, g := range r.Grad {
			scale = math.Max(scale, math.Abs(g))
		}
		for i, g := range r.Grad {
			// A gradient of exactly 0 in theory is rounding noise: compare with the scale of the row.
			if math.Abs(grad[i]-g) > 1e-12*scale {
				t.Errorf("%s gradient %d: got %v want %v", r.Name, i, grad[i], g)
			}
		}
	}
	if n == 0 {
		t.Fatal("no bolt rows found in the reference data")
	}
}

func TestBoltInvalid(t *testing.T) {
	_, e1 := md.BoltStiffness(1e-4, 8e-5, 2e11, 0, 0)
	_, e2 := md.BoltTorque(0.2, 0, 2e4)
	_, e3 := md.BoltedJoint(1e9, 3e9, -1, 1e4, 8e-5, 1e9, 2)
	_, e4 := md.BoltedJoint(1e9, 3e9, 1, 1e4, 8e-5, 1e9, 0)
	for _, c := range []struct {
		err  error
		name string
	}{{e1, "l_t"}, {e2, "d"}, {e3, "fi"}, {e4, "p"}} {
		var e *md.Error
		if !errors.Is(c.err, md.ErrOutOfRange) || !errors.As(c.err, &e) || e.Name != c.name {
			t.Errorf("%s: wrong error %v", c.name, c.err)
		}
	}
}

func TestBoltUncertain(t *testing.T) {
	m := md.Measured{Value: 0.2, StdDev: 0.01}
	u, err := md.BoltTorqueU(m, md.Exact(0.01), md.Exact(2e4))
	if err != nil || !near(u.Value, 40) || !near(u.StdDev, 2) {
		t.Fatalf("got %v %v", u, err)
	}
	j, err := md.BoltedJointU(md.Exact(1.2e9), md.Exact(3.5e9), md.Exact(2e4), md.Exact(1.2e4), md.Measured{Value: 8e-5, StdDev: 1e-6}, md.Exact(6e8), 2)
	if err != nil || j.BoltStress.StdDev <= 0 {
		t.Fatalf("got %v %v", j, err)
	}
}
