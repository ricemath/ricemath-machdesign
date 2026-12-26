package machdesign

import "math"

// Fracture mechanics and multiaxial fatigue: notch factors, stress intensity,
// critical crack length, Paris-law cycles and the Sines and Crossland
// criteria. Units are SI: stresses in Pa, lengths in m, K in Pa sqrt(m).

func atLeast(v, min float64, name string) error {
	if v < min {
		return outOfRange(name)
	}
	return nil
}

func positiveAll(v []float64, names []string) error {
	if err := checkFinite(v, names); err != nil {
		return err
	}
	return allPositive(v, names)
}

func notchFactorEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"kt", "q"}); err != nil {
		return eval{}, err
	}
	if err := atLeast(v[0], 1, "kt"); err != nil {
		return eval{}, err
	}
	if !(v[1] >= 0 && v[1] <= 1) {
		return eval{}, outOfRange("q")
	}
	x := dvars(v)
	return x[0].k(1).add(x[1].mul(x[0].sub(x[0].k(1)))).eval(), nil
}

// FatigueNotchFactor gives Kf = 1 + q (Kt - 1). kt is at least 1 and q is in 0 to 1.
func FatigueNotchFactor(kt, q float64) (float64, error) {
	return plain(notchFactorEval([]float64{kt, q}))
}

// FatigueNotchFactorPropagate is the form with correlated inputs (nil means independent).
func FatigueNotchFactorPropagate(values, stdDevs [2]float64, correlation [][]float64) (Propagated, error) {
	e, err := notchFactorEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// FatigueNotchFactorU is the form with standard deviations (inputs independent).
func FatigueNotchFactorU(kt, q Measured) (Uncertain, error) {
	return uForm(notchFactorEval, kt, q)
}

func petersonEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"r", "a"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:1], []string{"r"}); err != nil {
		return eval{}, err
	}
	if err := atLeast(v[1], 0, "a"); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return x[0].k(1).div(x[0].k(1).add(x[1].div(x[0]))).eval(), nil
}

// NotchSensitivityPeterson gives q = 1 / (1 + a/r). r is the notch radius in m
// (above 0) and a the material length in m (at least 0).
func NotchSensitivityPeterson(r, a float64) (float64, error) {
	return plain(petersonEval([]float64{r, a}))
}

// NotchSensitivityPetersonPropagate is the form with correlated inputs (nil means independent).
func NotchSensitivityPetersonPropagate(values, stdDevs [2]float64, correlation [][]float64) (Propagated, error) {
	e, err := petersonEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// NotchSensitivityPetersonU is the form with standard deviations (inputs independent).
func NotchSensitivityPetersonU(r, a Measured) (Uncertain, error) {
	return uForm(petersonEval, r, a)
}

func neuberEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"r", "rho"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:1], []string{"r"}); err != nil {
		return eval{}, err
	}
	if err := atLeast(v[1], 0, "rho"); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	s := x[0].k(0)
	if v[1] != 0 { // sqrt has no finite slope at 0: the slope for rho is given as 0 there
		s = x[1].div(x[0]).sqrt()
	}
	return x[0].k(1).div(x[0].k(1).add(s)).eval(), nil
}

// NotchSensitivityNeuber gives q = 1 / (1 + sqrt(rho/r)). r is the notch radius
// in m (above 0) and rho the material length in m (at least 0).
func NotchSensitivityNeuber(r, rho float64) (float64, error) {
	return plain(neuberEval([]float64{r, rho}))
}

// NotchSensitivityNeuberPropagate is the form with correlated inputs (nil means independent).
func NotchSensitivityNeuberPropagate(values, stdDevs [2]float64, correlation [][]float64) (Propagated, error) {
	e, err := neuberEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// NotchSensitivityNeuberU is the form with standard deviations (inputs independent).
func NotchSensitivityNeuberU(r, rho Measured) (Uncertain, error) {
	return uForm(neuberEval, r, rho)
}

func k1Eval(v []float64) (eval, error) {
	if err := positiveAll(v, []string{"sigma", "a", "y"}); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return x[2].mul(x[0]).mul(x[1].k(math.Pi).mul(x[1]).sqrt()).eval(), nil
}

// ModeIStressIntensity gives K_I = Y sigma sqrt(pi a) in Pa sqrt(m). sigma in
// Pa, a (crack length) in m and y (geometry factor) are above 0.
func ModeIStressIntensity(sigma, a, y float64) (float64, error) {
	return plain(k1Eval([]float64{sigma, a, y}))
}

// ModeIStressIntensityPropagate is the form with correlated inputs (nil means independent).
func ModeIStressIntensityPropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	e, err := k1Eval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ModeIStressIntensityU is the form with standard deviations (inputs independent).
func ModeIStressIntensityU(sigma, a, y Measured) (Uncertain, error) {
	return uForm(k1Eval, sigma, a, y)
}

func criticalEval(v []float64) (eval, error) {
	if err := positiveAll(v, []string{"kic", "sigma", "y"}); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	r := x[0].div(x[2].mul(x[1]))
	return r.mul(r).div(r.k(math.Pi)).eval(), nil
}

// CriticalCrackLength gives a_c = (K_Ic / (Y sigma))^2 / pi in m. kic in Pa
// sqrt(m), sigma in Pa and y are above 0.
func CriticalCrackLength(kic, sigma, y float64) (float64, error) {
	return plain(criticalEval([]float64{kic, sigma, y}))
}

// CriticalCrackLengthPropagate is the form with correlated inputs (nil means independent).
func CriticalCrackLengthPropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	e, err := criticalEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// CriticalCrackLengthU is the form with standard deviations (inputs independent).
func CriticalCrackLengthU(kic, sigma, y Measured) (Uncertain, error) {
	return uForm(criticalEval, kic, sigma, y)
}

func cSIEval(v []float64) (eval, error) {
	names := []string{"c", "m"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:1], names[:1]); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	// C_SI = C 1e-3 (1e-6)^m: mm to m, and MPa to Pa for dK.
	f := x[0].k(1.0 / 1000000.0).powd(x[1])
	return x[0].mul(x[0].k(1.0 / 1000.0)).mul(f).eval(), nil
}

// ParisCToSi converts the Paris coefficient C from mm per cycle and MPa sqrt(m)
// to m per cycle and Pa sqrt(m): C_SI = C 1e-3 (1e-6)^m. c is above 0.
func ParisCToSi(c, m float64) (float64, error) {
	return plain(cSIEval([]float64{c, m}))
}

// ParisCToSiPropagate is the form with correlated inputs (nil means independent).
func ParisCToSiPropagate(values, stdDevs [2]float64, correlation [][]float64) (Propagated, error) {
	e, err := cSIEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ParisCToSiU is the form with standard deviations (inputs independent).
func ParisCToSiU(c, m Measured) (Uncertain, error) {
	return uForm(cSIEval, c, m)
}

func parisEval(v []float64) (eval, error) {
	names := []string{"a0", "af", "delta_sigma", "y", "c", "m"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:5], names[:5]); err != nil {
		return eval{}, err
	}
	if v[1] <= v[0] {
		return eval{}, outOfRange("af")
	}
	x := dvars(v)
	a0, af, ds, y, c, m := x[0], x[1], x[2], x[3], x[4], x[5]
	// N = (af^e - a0^e) / (e C (Y ds)^m pi^(m/2)), e = 1 - m/2; written as
	// a0^e L expm1(e L)/(e L) / (..), L = ln(af/a0), which is stable near e = 0.
	half := m.mul(a0.k(1.0 / 2.0))
	e := a0.k(1).sub(half)
	l := af.div(a0).ln()
	g := e.mul(l).expm1OverX()
	num := a0.powd(e).mul(l).mul(g)
	den := c.mul(y.mul(ds).powd(m)).mul(a0.k(math.Pi).powd(half))
	return num.div(den).eval(), nil
}

// ParisCycles gives the number of cycles of a crack from a0 to af (m) at the
// stress range deltaSigma (Pa) with the geometry factor y and the Paris law
// da/dN = C (dK)^m in SI units.
func ParisCycles(a0, af, deltaSigma, y, c, m float64) (float64, error) {
	return plain(parisEval([]float64{a0, af, deltaSigma, y, c, m}))
}

// ParisCyclesPropagate is the form with correlated inputs (nil means independent).
func ParisCyclesPropagate(values, stdDevs [6]float64, correlation [][]float64) (Propagated, error) {
	e, err := parisEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ParisCyclesU is the form with standard deviations (inputs independent).
func ParisCyclesU(a0, af, deltaSigma, y, c, m Measured) (Uncertain, error) {
	return uForm(parisEval, a0, af, deltaSigma, y, c, m)
}

func gaussLegendre8() [8][2]float64 {
	const n = 8
	var out [n][2]float64
	for i := 0; i < n/2; i++ {
		x := math.Cos(math.Pi * (float64(i) + 0.75) / (n + 0.5))
		dp := 1.0
		for iter := 0; iter < 50; iter++ {
			p0, p1 := 1.0, x
			for k := 1; k < n; k++ {
				kf := float64(k)
				p2 := ((2*kf+1)*x*p1 - kf*p0) / (kf + 1)
				p0, p1 = p1, p2
			}
			dp = n * (x*p1 - p0) / (x*x - 1)
			dx := p1 / dp
			x -= dx
			if math.Abs(dx) < 2.220446049250313e-16 { // machine epsilon of float64
				break
			}
		}
		w := 2 / ((1 - x*x) * dp * dp)
		out[i] = [2]float64{-x, w}
		out[n-1-i] = [2]float64{x, w}
	}
	return out
}

// ParisCyclesWithGeometry gives the Paris cycles for a geometry factor y(a)
// that depends on the crack length. The integral over ln(a) uses `intervals`
// pieces with 8-point Gauss-Legendre. A non-nil kic (Pa sqrt(m)) refuses an af
// at or above the critical length.
func ParisCyclesWithGeometry(a0, af, deltaSigma, c, m float64, kic *float64, intervals int, y func(float64) float64) (float64, error) {
	v := []float64{a0, af, deltaSigma, c, m}
	names := []string{"a0", "af", "delta_sigma", "c", "m"}
	if err := checkFinite(v, names); err != nil {
		return 0, err
	}
	if err := allPositive(v[:4], names[:4]); err != nil {
		return 0, err
	}
	if af <= a0 {
		return 0, outOfRange("af")
	}
	if intervals <= 0 {
		return 0, outOfRange("intervals")
	}
	if kic != nil {
		k := *kic
		if math.IsNaN(k) || math.IsInf(k, 0) {
			return 0, notFinite("kic")
		}
		if k <= 0 {
			return 0, outOfRange("kic")
		}
		yf := y(af)
		if math.IsNaN(yf) || math.IsInf(yf, 0) {
			return 0, notFinite("y")
		}
		if yf*deltaSigma*math.Sqrt(math.Pi*af) >= k {
			return 0, outOfRange("af")
		}
	}
	u0, u1 := math.Log(a0), math.Log(af)
	h := (u1 - u0) / float64(intervals)
	rule := gaussLegendre8()
	total := 0.0
	for j := 0; j < intervals; j++ {
		mid := u0 + h*(float64(j)+0.5)
		for _, tw := range rule {
			a := math.Exp(mid + 0.5*h*tw[0])
			ya := y(a)
			if math.IsNaN(ya) || math.IsInf(ya, 0) {
				return 0, notFinite("y")
			}
			if ya <= 0 {
				return 0, outOfRange("y")
			}
			// da/dN = C (Y ds)^m (pi a)^(m/2); dN = a dln(a) / (da/dN)
			rate := c * math.Pow(ya*deltaSigma, m) * math.Pow(math.Pi*a, m*0.5)
			total += tw[1] * 0.5 * h * a / rate
		}
	}
	if math.IsNaN(total) || math.IsInf(total, 0) {
		return 0, notFinite("result")
	}
	return total, nil
}

func criterionEval(v []float64, k float64, names []string) (eval, error) {
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := atLeast(v[0], 0, names[0]); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[3:], names[3:]); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	d := x[0].add(x[0].k(k).mul(x[2]).mul(x[1]))
	if d.v <= 0 {
		return eval{}, outOfRange("loads")
	}
	return x[3].div(d).eval(), nil
}

func sinesEval(v []float64) (eval, error) {
	return criterionEval(v, 3, []string{"tau_oct_a", "sigma_h_mean", "alpha", "beta"})
}

func crosslandEval(v []float64) (eval, error) {
	return criterionEval(v, 1, []string{"sqrt_j2_a", "sigma_h_max", "alpha", "beta"})
}

// SinesCriterion gives the safety factor n = beta / (tau_oct_a + 3 alpha sigma_h_mean),
// of the Sines criterion. tauOctA is at least 0; beta is above 0.
func SinesCriterion(tauOctA, sigmaHMean, alpha, beta float64) (float64, error) {
	return plain(sinesEval([]float64{tauOctA, sigmaHMean, alpha, beta}))
}

// SinesCriterionPropagate is the form with correlated inputs (nil means independent).
func SinesCriterionPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := sinesEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// SinesCriterionU is the form with standard deviations (inputs independent).
func SinesCriterionU(tauOctA, sigmaHMean, alpha, beta Measured) (Uncertain, error) {
	return uForm(sinesEval, tauOctA, sigmaHMean, alpha, beta)
}

// CrosslandCriterion gives the safety factor n = beta / (sqrt_j2_a + alpha sigma_h_max),
// of the Crossland criterion. sqrtJ2A is at least 0; beta is above 0.
func CrosslandCriterion(sqrtJ2A, sigmaHMax, alpha, beta float64) (float64, error) {
	return plain(crosslandEval([]float64{sqrtJ2A, sigmaHMax, alpha, beta}))
}

// CrosslandCriterionPropagate is the form with correlated inputs (nil means independent).
func CrosslandCriterionPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := crosslandEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// CrosslandCriterionU is the form with standard deviations (inputs independent).
func CrosslandCriterionU(sqrtJ2A, sigmaHMax, alpha, beta Measured) (Uncertain, error) {
	return uForm(crosslandEval, sqrtJ2A, sigmaHMax, alpha, beta)
}

func sinesBetaEval(v []float64) (eval, error) {
	if err := positiveAll(v, []string{"f"}); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return x[0].k(2).sqrt().mul(x[0]).div(x[0].k(3)).eval(), nil
}

// SinesBeta gives beta = sqrt(2) f / 3 from the fully reversed bending limit f (Pa, above 0).
func SinesBeta(f float64) (float64, error) {
	return plain(sinesBetaEval([]float64{f}))
}

// SinesBetaPropagate is the form with correlated inputs (nil means independent).
func SinesBetaPropagate(values, stdDevs [1]float64, correlation [][]float64) (Propagated, error) {
	e, err := sinesBetaEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// SinesBetaU is the form with standard deviations (inputs independent).
func SinesBetaU(f Measured) (Uncertain, error) {
	return uForm(sinesBetaEval, f)
}

func crosslandAlphaEval(v []float64) (eval, error) {
	if err := positiveAll(v, []string{"t", "f"}); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	t, f := x[0], x[1]
	s3 := t.k(3).sqrt()
	return t.sub(f.div(s3)).div(f.div(t.k(3))).eval(), nil
}

// CrosslandAlpha gives alpha = (t - f/sqrt(3)) / (f/3) from the torsion limit t
// and the bending limit f (Pa, both above 0).
func CrosslandAlpha(t, f float64) (float64, error) {
	return plain(crosslandAlphaEval([]float64{t, f}))
}

// CrosslandAlphaPropagate is the form with correlated inputs (nil means independent).
func CrosslandAlphaPropagate(values, stdDevs [2]float64, correlation [][]float64) (Propagated, error) {
	e, err := crosslandAlphaEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// CrosslandAlphaU is the form with standard deviations (inputs independent).
func CrosslandAlphaU(t, f Measured) (Uncertain, error) {
	return uForm(crosslandAlphaEval, t, f)
}
