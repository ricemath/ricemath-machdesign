package machdesign

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

func srows(t *testing.T, prefix string) []fixture.ListRow {
	t.Helper()
	r, err := fixture.ListRows("stress.tsv", prefix)
	if err != nil {
		t.Fatal(err)
	}
	if len(r) == 0 {
		t.Fatalf("no fixture rows for %s", prefix)
	}
	return r
}

func tensorOf(v []float64) StressTensor3D {
	return StressTensor3D{v[0], v[1], v[2], v[3], v[4], v[5]}
}

func measuredTensor(v []float64, rel float64) MeasuredTensor3D {
	m := func(x float64) Measured { return Measured{x, rel * math.Abs(x)} }
	return MeasuredTensor3D{m(v[0]), m(v[1]), m(v[2]), m(v[3]), m(v[4]), m(v[5])}
}

// stressGrad compares a gradient with a fixture row: 1e-9 of the largest entry.
func stressGrad(t *testing.T, name string, got, want []float64) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("%s: %d vs %d entries", name, len(got), len(want))
	}
	scale := 0.0
	for _, w := range want {
		scale = math.Max(scale, math.Abs(w))
	}
	for i := range want {
		if math.Abs(got[i]-want[i]) > 1e-9*scale {
			t.Errorf("%s[%d]: %v vs %v", name, i, got[i], want[i])
		}
	}
}

func fin(t *testing.T, f SafetyFactor, err error) float64 {
	t.Helper()
	if err != nil || f.NoLoad {
		t.Fatalf("factor: %v %v", f, err)
	}
	return f.Value
}

func TestStressReplayVonMisesOctahedralTresca(t *testing.T) {
	for _, r := range srows(t, "von_mises_stress") {
		v, err := VonMisesStress(tensorOf(r.X))
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Y[0], 1e-12)
		p, err := VonMisesStressPropagate([6]float64(r.X), [6]float64{}, nil)
		if err != nil {
			t.Fatal(err)
		}
		stressGrad(t, r.Name, p.Gradient, r.Grad)
		if p.Output.Value != v {
			t.Error("value differs")
		}
	}
	for _, r := range srows(t, "octahedral_shear_stress") {
		v, err := OctahedralShearStress(r.X[0], r.X[1], r.X[2])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Y[0], 1e-12)
		p, _ := OctahedralShearStressPropagate([3]float64(r.X), [3]float64{}, nil)
		stressGrad(t, r.Name, p.Gradient, r.Grad)
	}
	for _, r := range srows(t, "tresca_stress") {
		v, err := TrescaStress(r.X[0], r.X[1], r.X[2])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, v, r.Y[0], 1e-12)
		p, _ := TrescaStressPropagate([3]float64(r.X), [3]float64{}, nil)
		stressGrad(t, r.Name, p.Gradient, r.Grad)
		w, _ := TrescaStress(r.X[2], r.X[0], r.X[1])
		close(t, r.Name+" order", w, r.Y[0], 1e-12)
	}
}

func TestStressReplaySafetyFactors(t *testing.T) {
	for _, r := range srows(t, "tresca_safety_factor") {
		f, err := TrescaSafetyFactor(r.X[0], r.X[1], r.X[2], r.X[3])
		close(t, r.Name, fin(t, f, err), r.Y[0], 1e-12)
		p, _ := TrescaSafetyFactorPropagate([4]float64(r.X), [4]float64{}, nil)
		stressGrad(t, r.Name, p.Gradient, r.Grad)
	}
	for _, r := range srows(t, "von_mises_safety_factor") {
		f, err := VonMisesSafetyFactor(tensorOf(r.X), r.X[6])
		close(t, r.Name, fin(t, f, err), r.Y[0], 1e-12)
		p, _ := VonMisesSafetyFactorPropagate([7]float64(r.X), [7]float64{}, nil)
		stressGrad(t, r.Name, p.Gradient, r.Grad)
	}
	sets := []struct {
		name string
		f    func(a, b, c, d float64) (SafetyFactor, error)
		p    func(v, s [4]float64, c [][]float64) (Propagated, error)
	}{
		{"max_normal_stress_safety_factor", MaxNormalStressSafetyFactor, MaxNormalStressSafetyFactorPropagate},
		{"coulomb_mohr_safety_factor", CoulombMohrSafetyFactor, CoulombMohrSafetyFactorPropagate},
		{"modified_mohr_safety_factor", ModifiedMohrSafetyFactor, ModifiedMohrSafetyFactorPropagate},
	}
	for _, s := range sets {
		rs := srows(t, s.name)
		if len(rs) != 6 {
			t.Fatalf("%s: %d rows", s.name, len(rs))
		}
		for _, r := range rs {
			f, err := s.f(r.X[0], r.X[1], r.X[2], r.X[3])
			close(t, r.Name, fin(t, f, err), r.Y[0], 1e-12)
			p, err := s.p([4]float64(r.X), [4]float64{}, nil)
			if err != nil {
				t.Fatal(err)
			}
			stressGrad(t, r.Name, p.Gradient, r.Grad)
		}
	}
	// stated numbers
	f, err := ModifiedMohrSafetyFactor(100e6, -100e6, 200e6, 800e6)
	close(t, "modified mohr", fin(t, f, err), 2, 1e-14)
	f, err = CoulombMohrSafetyFactor(100e6, -100e6, 200e6, 800e6)
	close(t, "coulomb mohr", fin(t, f, err), 1.6, 1e-14)
	// no load
	f, err = TrescaSafetyFactor(5, 5, 5, 300)
	if err != nil || !f.NoLoad {
		t.Errorf("no load: %v %v", f, err)
	}
}

func TestStressReplayPrincipalInvariants(t *testing.T) {
	rs := srows(t, "principal_stresses_3d")
	for _, r := range rs {
		w, err := PrincipalStresses3D(tensorOf(r.X))
		if err != nil {
			t.Fatal(err)
		}
		for i := range w {
			close(t, r.Name, w[i], r.Y[i], 1e-12)
		}
	}
	w, _ := PrincipalStresses3D(tensorOf(rs[2].X))
	if !(w[0] > w[1] && w[1] > w[2]) {
		t.Errorf("close roots lost: %v", w)
	}
	u, err := PrincipalStresses3DU(measuredTensor(rs[0].X, 0.01))
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range u {
		if f.Err != nil || f.Uncertain.StdDev <= 0 {
			t.Errorf("field: %v", f)
		}
	}
	// equal roots have no derivative
	m := Exact(5)
	s, _ := NewMeasured(5, 1)
	eq, _ := PrincipalStresses3DU(MeasuredTensor3D{s, m, m, Exact(0), Exact(0), Exact(0)})
	if !errors.Is(eq[1].Err, ErrUnavailable) {
		t.Errorf("equal roots: %v", eq)
	}
	for _, r := range srows(t, "stress_invariants_3d") {
		i, err := StressInvariants3D(tensorOf(r.X))
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, i.I1, r.Y[0], 1e-12)
		close(t, r.Name, i.I2, r.Y[1], 1e-12)
		close(t, r.Name, i.I3, r.Y[2], 1e-12)
		iu, err := StressInvariants3DU(measuredTensor(r.X, 0.01))
		if err != nil || iu.I1.Value != i.I1 || iu.I3.StdDev <= 0 {
			t.Errorf("invariants U: %v %v", iu, err)
		}
	}
}

func TestStressReplayTransformAndMohr(t *testing.T) {
	for _, r := range srows(t, "stress_transform_2d") {
		x, err := StressTransform2D(r.X[0], r.X[1], r.X[2], r.X[3])
		if err != nil {
			t.Fatal(err)
		}
		close(t, r.Name, x.SigmaX, r.Y[0], 1e-12)
		close(t, r.Name, x.SigmaY, r.Y[1], 1e-12)
		close(t, r.Name, x.Tau, r.Y[2], 1e-12)
		b, _ := StressTransform2D(x.SigmaX, x.SigmaY, x.Tau, -r.X[3])
		close(t, "back x", b.SigmaX, r.X[0], 1e-12)
		close(t, "back y", b.SigmaY, r.X[1], 1e-12)
		close(t, "back tau", b.Tau, r.X[2], 1e-12)
		m := func(v float64) Measured { return Measured{v, 1e5} }
		u, err := StressTransform2DU(m(r.X[0]), m(r.X[1]), m(r.X[2]), Measured{r.X[3], 0.01})
		if err != nil || u.SigmaX.Value != x.SigmaX || u.Tau.StdDev <= 0 {
			t.Errorf("transform U: %v %v", u, err)
		}
	}
	for _, r := range srows(t, "mohr_circle_2d") {
		m, err := MohrCircle2D(r.X[0], r.X[1], r.X[2])
		if err != nil {
			t.Fatal(err)
		}
		for i, got := range []float64{m.Centre, m.Radius, m.Sigma1, m.Sigma2, m.TauMax, m.ThetaP} {
			close(t, r.Name, got, r.Y[i], 1e-12)
		}
	}
	if m, _ := MohrCircle2D(5, 5, 0); m.ThetaP != 0 {
		t.Error("theta_p at radius 0")
	}
	z := Measured{5, 1}
	if u, err := MohrCircle2DU(z, z, Exact(0)); err != nil || !errors.Is(u.Radius.Err, ErrUnavailable) {
		t.Errorf("radius 0: %v %v", u, err)
	}
	// The std dev of theta_p matches a finite step of the plain function.
	sx, sy, tt, h := 80e6, -20e6, 25e6, 1.0
	th := func(a, b, c float64) float64 { m, _ := MohrCircle2D(a, b, c); return m.ThetaP }
	g := []float64{(th(sx+h, sy, tt) - th(sx-h, sy, tt)) / (2 * h), (th(sx, sy+h, tt) - th(sx, sy-h, tt)) / (2 * h),
		(th(sx, sy, tt+h) - th(sx, sy, tt-h)) / (2 * h)}
	sd := 1e6
	u, err := MohrCircle2DU(Measured{sx, sd}, Measured{sy, sd}, Measured{tt, sd})
	if err != nil {
		t.Fatal(err)
	}
	close(t, "theta_p sd", u.ThetaP.Uncertain.StdDev, sd*math.Sqrt(g[0]*g[0]+g[1]*g[1]+g[2]*g[2]), 1e-6)
}

func TestStressSeamWarningAndBadCorrelation(t *testing.T) {
	u, err := ModifiedMohrSafetyFactorU(Measured{100, 5}, Measured{-100, 5}, Exact(200), Exact(800))
	if err != nil || u.Warning == nil || u.Warning.Kind != WarningNearLimit {
		t.Errorf("seam: %v %v", u, err)
	}
	bad := [][]float64{{1, 0.5, 0, 0}, {0.4, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}}
	_, err = ModifiedMohrSafetyFactorPropagate([4]float64{100, -90, 200, 800}, [4]float64{1, 1, 1, 1}, bad)
	if !errors.Is(err, ErrBadCorrelation) {
		t.Errorf("bad correlation: %v", err)
	}
}

func TestStressInvalidInputs(t *testing.T) {
	nan := math.NaN()
	ok := StressTensor3D{1, 2, 3, 0, 0, 0}
	nanT := StressTensor3D{XX: 1, YY: nan}
	_, e1 := StressTransform2D(1, 1, 1, nan)
	_, e2 := MohrCircle2D(1, nan, 1)
	_, e3 := StressInvariants3D(nanT)
	_, e4 := PrincipalStresses3D(nanT)
	_, e5 := OctahedralShearStress(1, 2, nan)
	_, e6 := VonMisesStress(nanT)
	_, e7 := TrescaStress(nan, 0, 0)
	_, e8 := VonMisesSafetyFactor(ok, 0)
	_, e9 := TrescaSafetyFactor(1, 2, 3, -1)
	_, e10 := MaxNormalStressSafetyFactor(1, 2, 200, 800)
	_, e11 := CoulombMohrSafetyFactor(2, 1, 0, 800)
	_, e12 := ModifiedMohrSafetyFactor(2, 1, 800, 200)
	_, e13 := VonMisesStressU(MeasuredTensor3D{XX: Exact(nan)})
	for i, c := range []struct {
		err  error
		kind error
		arg  string
	}{
		{e1, ErrNotFinite, "theta"}, {e2, ErrNotFinite, "sigma_y"}, {e3, ErrNotFinite, "yy"},
		{e4, ErrNotFinite, "yy"}, {e5, ErrNotFinite, "sigma_3"}, {e6, ErrNotFinite, "yy"},
		{e7, ErrNotFinite, "sigma_1"}, {e8, ErrOutOfRange, "sy"}, {e9, ErrOutOfRange, "sy"},
		{e10, ErrOutOfRange, "s1"}, {e11, ErrOutOfRange, "sut"}, {e12, ErrOutOfRange, "suc"},
		{e13, ErrNotFinite, "xx"},
	} {
		if !errors.Is(c.err, c.kind) || argOf(c.err) != c.arg {
			t.Errorf("case %d: %v", i+1, c.err)
		}
	}
}
