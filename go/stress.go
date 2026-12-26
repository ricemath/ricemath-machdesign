package machdesign

import "math"

// Plane and 3D stress: transformation, Mohr circle, invariants, principal
// stresses, equivalent stresses and the safety factors of the static failure
// criteria. Stresses are in Pa and angles in rad. The tensor entries are
// xx, yy, zz (normal) and xy, yz, zx (shear).

const tolJacobi = 1e-34 // stop of the Jacobi sweeps (squared relative size; not a physical value)

// StressTensor3D is a symmetric stress tensor in Pa.
type StressTensor3D struct {
	XX, YY, ZZ, XY, YZ, ZX float64
}

// MeasuredTensor3D is a stress tensor whose entries have standard deviations.
type MeasuredTensor3D struct {
	XX, YY, ZZ, XY, YZ, ZX Measured
}

func (t StressTensor3D) array() []float64 { return []float64{t.XX, t.YY, t.ZZ, t.XY, t.YZ, t.ZX} }

func (t MeasuredTensor3D) array() []Measured {
	return []Measured{t.XX, t.YY, t.ZZ, t.XY, t.YZ, t.ZX}
}

func (t MeasuredTensor3D) split() (v, u []float64) {
	for _, m := range t.array() {
		v, u = append(v, m.value), append(u, m.stdDev)
	}
	return v, u
}

var tensorNames = []string{"xx", "yy", "zz", "xy", "yz", "zx"}

// SafetyFactor is a safety factor. NoLoad is true when the load is 0 and the factor is infinite.
type SafetyFactor struct {
	Value  float64
	NoLoad bool
}

// Field is one result of a form that can be unavailable at a point: Err holds
// the error of kind Unavailable and Uncertain is not used then.
type Field struct {
	Uncertain Uncertain
	Err       error
}

func intoFactor(x float64) SafetyFactor {
	if math.IsInf(x, 0) {
		return SafetyFactor{NoLoad: true}
	}
	return SafetyFactor{Value: x}
}

func one(value float64, g, u []float64) Uncertain {
	return Uncertain{Value: value, StdDev: variance(g, u, nil)}
}

// Transform2D is the stress state after a turn.
type Transform2D struct{ SigmaX, SigmaY, Tau float64 }

// Transform2DUncertain is Transform2D with standard deviations.
type Transform2DUncertain struct{ SigmaX, SigmaY, Tau Uncertain }

type part struct {
	v float64
	g []float64
}

func transformParts(sx, sy, txy, theta float64) ([3]part, error) {
	var out [3]part
	if err := checkFinite([]float64{sx, sy, txy, theta}, []string{"sigma_x", "sigma_y", "tau_xy", "theta"}); err != nil {
		return out, err
	}
	s, c := math.Sin(2*theta), math.Cos(2*theta)
	d := (sx - sy) / 2
	x := (sx+sy)/2 + d*c + txy*s
	tau := -d*s + txy*c
	out[0] = part{x, []float64{0.5 + 0.5*c, 0.5 - 0.5*c, s, 2 * tau}}
	out[1] = part{sx + sy - x, []float64{0.5 - 0.5*c, 0.5 + 0.5*c, -s, -2 * tau}}
	out[2] = part{tau, []float64{-0.5 * s, 0.5 * s, c, -(x - (sx + sy - x))}}
	return out, nil
}

// StressTransform2D gives the stresses on a plane turned by theta (rad):
// sigma_x' = (sx + sy)/2 + (sx - sy)/2 cos 2t + txy sin 2t, and the shear.
func StressTransform2D(sigmaX, sigmaY, tauXY, theta float64) (Transform2D, error) {
	p, err := transformParts(sigmaX, sigmaY, tauXY, theta)
	if err != nil {
		return Transform2D{}, err
	}
	return Transform2D{p[0].v, p[1].v, p[2].v}, nil
}

// StressTransform2DU is the form with standard deviations (inputs independent).
func StressTransform2DU(sigmaX, sigmaY, tauXY, theta Measured) (Transform2DUncertain, error) {
	p, err := transformParts(sigmaX.value, sigmaY.value, tauXY.value, theta.value)
	if err != nil {
		return Transform2DUncertain{}, err
	}
	u := []float64{sigmaX.stdDev, sigmaY.stdDev, tauXY.stdDev, theta.stdDev}
	return Transform2DUncertain{one(p[0].v, p[0].g, u), one(p[1].v, p[1].g, u), one(p[2].v, p[2].g, u)}, nil
}

// MohrCircle is the Mohr circle of a plane stress state.
type MohrCircle struct {
	Centre, Radius, Sigma1, Sigma2, TauMax, ThetaP float64
}

// MohrCircleUncertain is MohrCircle with a Field for each entry.
type MohrCircleUncertain struct {
	Centre, Radius, Sigma1, Sigma2, TauMax, ThetaP Field
}

// MohrCircle2D gives the centre, radius, principal stresses, largest shear and
// the angle theta_p of the principal plane (0 when the radius is 0).
func MohrCircle2D(sigmaX, sigmaY, tauXY float64) (MohrCircle, error) {
	if err := checkFinite([]float64{sigmaX, sigmaY, tauXY}, []string{"sigma_x", "sigma_y", "tau_xy"}); err != nil {
		return MohrCircle{}, err
	}
	centre := (sigmaX + sigmaY) / 2
	radius := math.Hypot((sigmaX-sigmaY)/2, tauXY)
	thetaP := 0.0
	if radius != 0 {
		thetaP = math.Atan2(2*tauXY, sigmaX-sigmaY) / 2
	}
	return MohrCircle{centre, radius, centre + radius, centre - radius, radius, thetaP}, nil
}

// MohrCircle2DU is the form with standard deviations (inputs independent).
func MohrCircle2DU(sigmaX, sigmaY, tauXY Measured) (MohrCircleUncertain, error) {
	m, err := MohrCircle2D(sigmaX.value, sigmaY.value, tauXY.value)
	if err != nil {
		return MohrCircleUncertain{}, err
	}
	u := []float64{sigmaX.stdDev, sigmaY.stdDev, tauXY.stdDev}
	anySD := false
	for _, s := range u {
		anySD = anySD || s > 0
	}
	a, t, r := (sigmaX.value-sigmaY.value)/2, tauXY.value, m.Radius
	field := func(value float64, g []float64, needsR bool) Field {
		if needsR && r == 0 && anySD {
			return Field{Err: &Error{Kind: KindUnavailable, Reason: "the derivative is not finite at radius 0"}}
		}
		if needsR && r == 0 {
			g = []float64{0, 0, 0}
		}
		return Field{Uncertain: one(value, g, u)}
	}
	dr, dth := []float64{0, 0, 0}, []float64{0, 0, 0}
	if r != 0 {
		den := 4*a*a + 4*t*t
		dr = []float64{a / (2 * r), -a / (2 * r), t / r}
		dth = []float64{-t / den, t / den, 2 * a / den}
	}
	plus := []float64{0.5 + dr[0], 0.5 + dr[1], dr[2]}
	minus := []float64{0.5 - dr[0], 0.5 - dr[1], -dr[2]}
	return MohrCircleUncertain{
		Centre: field(m.Centre, []float64{0.5, 0.5, 0}, false),
		Radius: field(m.Radius, dr, true),
		Sigma1: field(m.Sigma1, plus, true),
		Sigma2: field(m.Sigma2, minus, true),
		TauMax: field(m.TauMax, dr, true),
		ThetaP: field(m.ThetaP, dth, true),
	}, nil
}

// Invariants holds the invariants I1, I2 and I3 of a stress tensor.
type Invariants struct{ I1, I2, I3 float64 }

// InvariantsUncertain is Invariants with standard deviations.
type InvariantsUncertain struct{ I1, I2, I3 Uncertain }

func invariantsParts(t []float64) [3]part {
	xx, yy, zz, xy, yz, zx := t[0], t[1], t[2], t[3], t[4], t[5]
	return [3]part{
		{xx + yy + zz, []float64{1, 1, 1, 0, 0, 0}},
		{xx*yy + yy*zz + zz*xx - xy*xy - yz*yz - zx*zx,
			[]float64{yy + zz, xx + zz, xx + yy, -2 * xy, -2 * yz, -2 * zx}},
		{xx*yy*zz + 2*xy*yz*zx - xx*yz*yz - yy*zx*zx - zz*xy*xy,
			[]float64{yy*zz - yz*yz, xx*zz - zx*zx, xx*yy - xy*xy,
				2*yz*zx - 2*zz*xy, 2*xy*zx - 2*xx*yz, 2*xy*yz - 2*yy*zx}},
	}
}

// StressInvariants3D gives I1 (trace), I2 and I3 (determinant) of the tensor.
func StressInvariants3D(t StressTensor3D) (Invariants, error) {
	a := t.array()
	if err := checkFinite(a, tensorNames); err != nil {
		return Invariants{}, err
	}
	p := invariantsParts(a)
	return Invariants{p[0].v, p[1].v, p[2].v}, nil
}

// StressInvariants3DU is the form with standard deviations (inputs independent).
func StressInvariants3DU(t MeasuredTensor3D) (InvariantsUncertain, error) {
	v, u := t.split()
	if err := checkFinite(v, tensorNames); err != nil {
		return InvariantsUncertain{}, err
	}
	p := invariantsParts(v)
	return InvariantsUncertain{one(p[0].v, p[0].g, u), one(p[1].v, p[1].g, u), one(p[2].v, p[2].g, u)}, nil
}

func jacobi3(t []float64) ([3]float64, [3][3]float64) {
	a := [3][3]float64{{t[0], t[3], t[5]}, {t[3], t[1], t[4]}, {t[5], t[4], t[2]}}
	v := [3][3]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	for sweep := 0; sweep < 60; sweep++ {
		off := a[0][1]*a[0][1] + a[1][2]*a[1][2] + a[0][2]*a[0][2]
		diag := a[0][0]*a[0][0] + a[1][1]*a[1][1] + a[2][2]*a[2][2]
		if off <= tolJacobi*diag || off == 0 {
			break
		}
		for _, pq := range [][2]int{{0, 1}, {1, 2}, {0, 2}} {
			p, q := pq[0], pq[1]
			if a[p][q] == 0 {
				continue
			}
			theta := (a[q][q] - a[p][p]) / (2 * a[p][q])
			tt := math.Copysign(1, theta) / (math.Abs(theta) + math.Sqrt(theta*theta+1))
			if theta == 0 {
				tt = 1
			}
			c := 1 / math.Sqrt(tt*tt+1)
			s := tt * c
			for k := 0; k < 3; k++ {
				akp, akq := a[k][p], a[k][q]
				a[k][p] = c*akp - s*akq
				a[k][q] = s*akp + c*akq
			}
			for k := 0; k < 3; k++ {
				apk, aqk := a[p][k], a[q][k]
				a[p][k] = c*apk - s*aqk
				a[q][k] = s*apk + c*aqk
			}
			for r := 0; r < 3; r++ {
				vp, vq := v[r][p], v[r][q]
				v[r][p] = c*vp - s*vq
				v[r][q] = s*vp + c*vq
			}
		}
	}
	idx := [3]int{0, 1, 2}
	w := [3]float64{a[0][0], a[1][1], a[2][2]}
	for i := 0; i < 3; i++ {
		for j := 0; j < 2-i; j++ {
			if w[idx[j]] < w[idx[j+1]] {
				idx[j], idx[j+1] = idx[j+1], idx[j]
			}
		}
	}
	var vals [3]float64
	var vecs [3][3]float64
	for k := 0; k < 3; k++ {
		vals[k] = w[idx[k]]
		vecs[k] = [3]float64{v[0][idx[k]], v[1][idx[k]], v[2][idx[k]]}
	}
	return vals, vecs
}

// PrincipalStresses3D gives the principal stresses, largest first, in Pa.
func PrincipalStresses3D(t StressTensor3D) ([3]float64, error) {
	a := t.array()
	if err := checkFinite(a, tensorNames); err != nil {
		return [3]float64{}, err
	}
	w, _ := jacobi3(a)
	return w, nil
}

// PrincipalStresses3DU is the form with standard deviations (inputs independent).
// A principal stress that equals another one has no derivative: its Field holds
// an error of kind Unavailable when an input has a standard deviation.
func PrincipalStresses3DU(t MeasuredTensor3D) ([3]Field, error) {
	var out [3]Field
	v, u := t.split()
	if err := checkFinite(v, tensorNames); err != nil {
		return out, err
	}
	w, e := jacobi3(v)
	scale := math.Max(math.Abs(w[0]), math.Abs(w[2]))
	anySD := false
	for _, s := range u {
		anySD = anySD || s > 0
	}
	for k := 0; k < 3; k++ {
		near := func(j int) bool { return math.Abs(w[k]-w[j]) <= tolRel*scale }
		degenerate := (k > 0 && near(k-1)) || (k < 2 && near(k+1))
		if degenerate && anySD {
			out[k] = Field{Err: &Error{Kind: KindUnavailable, Reason: "two principal stresses are equal"}}
			continue
		}
		x := e[k]
		g := []float64{x[0] * x[0], x[1] * x[1], x[2] * x[2], 2 * x[0] * x[1], 2 * x[1] * x[2], 2 * x[2] * x[0]}
		out[k] = Field{Uncertain: one(w[k], g, u)}
	}
	return out, nil
}

func names3(a string) []string { return []string{a, "sigma_2", "sigma_3"} }

func octahedralEval(v []float64) (eval, error) {
	if err := checkFinite(v, names3("sigma_1")); err != nil {
		return eval{}, err
	}
	s1, s2, s3 := v[0], v[1], v[2]
	q := (s1-s2)*(s1-s2) + (s2-s3)*(s2-s3) + (s3-s1)*(s3-s1)
	r := math.Sqrt(q)
	k := 6 * r
	return eval{value: r / 3, grad: []float64{
		2 * (2*s1 - s2 - s3) / k, 2 * (2*s2 - s1 - s3) / k, 2 * (2*s3 - s1 - s2) / k}}, nil
}

// OctahedralShearStress gives sqrt((s1-s2)^2 + (s2-s3)^2 + (s3-s1)^2) / 3 in Pa.
func OctahedralShearStress(s1, s2, s3 float64) (float64, error) {
	e, err := octahedralEval([]float64{s1, s2, s3})
	return e.value, err
}

// OctahedralShearStressPropagate is the form with correlated inputs (s1, s2, s3).
func OctahedralShearStressPropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	e, err := octahedralEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// OctahedralShearStressU is the form with standard deviations (inputs independent).
func OctahedralShearStressU(s1, s2, s3 Measured) (Uncertain, error) {
	return uForm(octahedralEval, s1, s2, s3)
}

func vonMisesEval(v []float64) (eval, error) {
	if err := checkFinite(v, tensorNames); err != nil {
		return eval{}, err
	}
	xx, yy, zz, xy, yz, zx := v[0], v[1], v[2], v[3], v[4], v[5]
	q := 0.5*((xx-yy)*(xx-yy)+(yy-zz)*(yy-zz)+(zz-xx)*(zz-xx)) + 3*(xy*xy+yz*yz+zx*zx)
	r := math.Sqrt(q)
	k := 2 * r
	return eval{value: r, grad: []float64{
		(2*xx - yy - zz) / k, (2*yy - xx - zz) / k, (2*zz - xx - yy) / k, 6 * xy / k, 6 * yz / k, 6 * zx / k}}, nil
}

// VonMisesStress gives the von Mises equivalent stress of the tensor in Pa.
func VonMisesStress(t StressTensor3D) (float64, error) {
	e, err := vonMisesEval(t.array())
	return e.value, err
}

// VonMisesStressPropagate is the form with correlated inputs (xx, yy, zz, xy, yz, zx).
func VonMisesStressPropagate(values, stdDevs [6]float64, correlation [][]float64) (Propagated, error) {
	e, err := vonMisesEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// VonMisesStressU is the form with standard deviations (inputs independent).
func VonMisesStressU(t MeasuredTensor3D) (Uncertain, error) {
	return uForm(vonMisesEval, t.array()...)
}

func trescaEval(v []float64) (eval, error) {
	if err := checkFinite(v, names3("sigma_1")); err != nil {
		return eval{}, err
	}
	hi, lo := 0, 0
	for i := 1; i < 3; i++ {
		if v[i] > v[hi] {
			hi = i
		}
		if v[i] < v[lo] {
			lo = i
		}
	}
	grad := make([]float64, 3)
	if hi != lo {
		grad[hi], grad[lo] = 1, -1
	}
	return eval{value: v[hi] - v[lo], grad: grad}, nil
}

// TrescaStress gives the largest principal stress minus the smallest in Pa (any order).
func TrescaStress(s1, s2, s3 float64) (float64, error) {
	e, err := trescaEval([]float64{s1, s2, s3})
	return e.value, err
}

// TrescaStressPropagate is the form with correlated inputs (s1, s2, s3).
func TrescaStressPropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	e, err := trescaEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// TrescaStressU is the form with standard deviations (inputs independent).
func TrescaStressU(s1, s2, s3 Measured) (Uncertain, error) {
	return uForm(trescaEval, s1, s2, s3)
}

func positive(v float64, name string) error {
	return allPositive([]float64{v}, []string{name})
}

// ratioEval gives num / den with its gradient; den <= 0 gives +Inf (no load).
func ratioEval(num float64, dnum []float64, den float64, dden []float64) (float64, []float64) {
	g := make([]float64, len(dnum))
	if den <= 0 {
		for i := range g {
			g[i] = math.NaN()
		}
		return math.Inf(1), g
	}
	n := num / den
	for i := range g {
		g[i] = (dnum[i] - n*dden[i]) / den
	}
	return n, g
}

func vonMisesSFEval(v []float64) (eval, error) {
	if err := positive(v[6], "sy"); err != nil {
		return eval{}, err
	}
	vm, err := vonMisesEval(v[:6])
	if err != nil {
		return eval{}, err
	}
	dden := append(append([]float64(nil), vm.grad...), 0)
	dnum := make([]float64, 7)
	dnum[6] = 1
	value, grad := ratioEval(v[6], dnum, vm.value, dden)
	return eval{value: value, grad: grad}, nil
}

// VonMisesSafetyFactor gives sy divided by the von Mises stress; sy (Pa) is above 0.
func VonMisesSafetyFactor(t StressTensor3D, sy float64) (SafetyFactor, error) {
	e, err := vonMisesSFEval(append(t.array(), sy))
	return intoFactor(e.value), err
}

// VonMisesSafetyFactorPropagate is the form with correlated inputs (xx, yy, zz, xy, yz, zx, sy).
func VonMisesSafetyFactorPropagate(values, stdDevs [7]float64, correlation [][]float64) (Propagated, error) {
	e, err := vonMisesSFEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// VonMisesSafetyFactorU is the form with standard deviations (inputs independent).
func VonMisesSafetyFactorU(t MeasuredTensor3D, sy Measured) (Uncertain, error) {
	return uForm(vonMisesSFEval, append(t.array(), sy)...)
}

func trescaSFEval(v []float64) (eval, error) {
	if err := positive(v[3], "sy"); err != nil {
		return eval{}, err
	}
	t, err := trescaEval(v[:3])
	if err != nil {
		return eval{}, err
	}
	value, grad := ratioEval(v[3], []float64{0, 0, 0, 1}, t.value, []float64{t.grad[0], t.grad[1], t.grad[2], 0})
	return eval{value: value, grad: grad}, nil
}

// TrescaSafetyFactor gives sy divided by the Tresca stress; sy (Pa) is above 0.
func TrescaSafetyFactor(s1, s2, s3, sy float64) (SafetyFactor, error) {
	e, err := trescaSFEval([]float64{s1, s2, s3, sy})
	return intoFactor(e.value), err
}

// TrescaSafetyFactorPropagate is the form with correlated inputs (s1, s2, s3, sy).
func TrescaSafetyFactorPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := trescaSFEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// TrescaSafetyFactorU is the form with standard deviations (inputs independent).
func TrescaSafetyFactorU(s1, s2, s3, sy Measured) (Uncertain, error) {
	return uForm(trescaSFEval, s1, s2, s3, sy)
}

func checkPair(v []float64) error {
	if err := checkFinite(v[:2], []string{"s1", "s3"}); err != nil {
		return err
	}
	if err := positive(v[2], "sut"); err != nil {
		return err
	}
	if err := positive(v[3], "suc"); err != nil {
		return err
	}
	if v[0] < v[1] {
		return outOfRange("s1")
	}
	return nil
}

var (
	dSut = []float64{0, 0, 1, 0}
	dS1  = []float64{1, 0, 0, 0}
	dSuc = []float64{0, 0, 0, 1}
	dNS3 = []float64{0, -1, 0, 0}
)

func maxNormalEval(v []float64) (eval, error) {
	if err := checkPair(v); err != nil {
		return eval{}, err
	}
	s1, s3, sut, suc := v[0], v[1], v[2], v[3]
	tv, tg := ratioEval(sut, dSut, s1, dS1)
	cv, cg := ratioEval(suc, dSuc, -s3, dNS3)
	value, grad := tv, tg
	switch {
	case s3 >= 0:
	case s1 <= 0:
		value, grad = cv, cg
	case tv <= cv:
	default:
		value, grad = cv, cg
	}
	var seams []seam
	if s1 > 0 && s3 < 0 {
		g := make([]float64, 4)
		for i := range g {
			g[i] = tg[i] - cg[i]
		}
		seams = append(seams, seam{tv - cv, g, "s1 and s3 (tension or compression governs)"})
	}
	return eval{value: value, grad: grad, seams: seams}, nil
}

// MaxNormalStressSafetyFactor gives the safety factor of the maximum normal
// stress criterion from the principal stresses s1 >= s3 and the strengths
// sut (tension) and suc (compression), all in Pa; sut and suc are above 0.
func MaxNormalStressSafetyFactor(s1, s3, sut, suc float64) (SafetyFactor, error) {
	e, err := maxNormalEval([]float64{s1, s3, sut, suc})
	return intoFactor(e.value), err
}

// MaxNormalStressSafetyFactorPropagate is the form with correlated inputs (s1, s3, sut, suc).
func MaxNormalStressSafetyFactorPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := maxNormalEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// MaxNormalStressSafetyFactorU is the form with standard deviations (inputs independent).
func MaxNormalStressSafetyFactorU(s1, s3, sut, suc Measured) (Uncertain, error) {
	return uForm(maxNormalEval, s1, s3, sut, suc)
}

func coulombMohrEval(v []float64) (eval, error) {
	if err := checkPair(v); err != nil {
		return eval{}, err
	}
	s1, s3, sut, suc := v[0], v[1], v[2], v[3]
	var value float64
	var grad []float64
	switch {
	case s3 >= 0:
		value, grad = ratioEval(sut, dSut, s1, dS1)
	case s1 <= 0:
		value, grad = ratioEval(suc, dSuc, -s3, dNS3)
	default:
		d := s1/sut - s3/suc
		dd := []float64{1 / sut, -1 / suc, -s1 / (sut * sut), s3 / (suc * suc)}
		n := 1 / d
		value, grad = n, make([]float64, 4)
		for i, x := range dd {
			grad[i] = -n * n * x
		}
	}
	seams := []seam{{s3, []float64{0, 1, 0, 0}, "s3 (sign change)"}, {s1, []float64{1, 0, 0, 0}, "s1 (sign change)"}}
	return eval{value: value, grad: grad, seams: seams}, nil
}

// CoulombMohrSafetyFactor gives the safety factor of the Coulomb-Mohr criterion
// (same inputs as MaxNormalStressSafetyFactor).
func CoulombMohrSafetyFactor(s1, s3, sut, suc float64) (SafetyFactor, error) {
	e, err := coulombMohrEval([]float64{s1, s3, sut, suc})
	return intoFactor(e.value), err
}

// CoulombMohrSafetyFactorPropagate is the form with correlated inputs (s1, s3, sut, suc).
func CoulombMohrSafetyFactorPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := coulombMohrEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// CoulombMohrSafetyFactorU is the form with standard deviations (inputs independent).
func CoulombMohrSafetyFactorU(s1, s3, sut, suc Measured) (Uncertain, error) {
	return uForm(coulombMohrEval, s1, s3, sut, suc)
}

func modifiedMohrEval(v []float64) (eval, error) {
	if err := checkPair(v); err != nil {
		return eval{}, err
	}
	s1, s3, sut, suc := v[0], v[1], v[2], v[3]
	if suc < sut {
		return eval{}, outOfRange("suc")
	}
	var value float64
	var grad []float64
	switch {
	case s3 >= 0 || (s1 > 0 && -s3 <= s1):
		value, grad = ratioEval(sut, dSut, s1, dS1)
	case s1 <= 0:
		value, grad = ratioEval(suc, dSuc, -s3, dNS3)
	default:
		d := s1/sut - (s1+s3)/suc
		dd := []float64{1/sut - 1/suc, -1 / suc, -s1 / (sut * sut), (s1 + s3) / (suc * suc)}
		n := 1 / d
		value, grad = n, make([]float64, 4)
		for i, x := range dd {
			grad[i] = -n * n * x
		}
	}
	seams := []seam{{s1 + s3, []float64{1, 1, 0, 0}, "s1 and s3 (|s3| = s1)"}, {s3, []float64{0, 1, 0, 0}, "s3 (sign change)"}}
	return eval{value: value, grad: grad, seams: seams}, nil
}

// ModifiedMohrSafetyFactor gives the safety factor of the modified Mohr
// criterion (same inputs as MaxNormalStressSafetyFactor; suc must not be below sut).
func ModifiedMohrSafetyFactor(s1, s3, sut, suc float64) (SafetyFactor, error) {
	e, err := modifiedMohrEval([]float64{s1, s3, sut, suc})
	return intoFactor(e.value), err
}

// ModifiedMohrSafetyFactorPropagate is the form with correlated inputs (s1, s3, sut, suc).
func ModifiedMohrSafetyFactorPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := modifiedMohrEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ModifiedMohrSafetyFactorU is the form with standard deviations (inputs independent).
func ModifiedMohrSafetyFactorU(s1, s3, sut, suc Measured) (Uncertain, error) {
	return uForm(modifiedMohrEval, s1, s3, sut, suc)
}
