package machdesign

import "math"

func atLeast(v, min float64, name string) error {
	if v < min {
		return &Error{Kind: KindOutOfRange, Name: name}
	}
	return nil
}

func notchFactorEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"kt", "q"}); err != nil {
		return eval{}, err
	}
	if err := atLeast(v[0], 1, "kt"); err != nil {
		return eval{}, err
	}
	if v[1] < 0 || v[1] > 1 {
		return eval{}, &Error{Kind: KindOutOfRange, Name: "q"}
	}
	x := vars(v)
	return x[0].k(1).add(x[1].mul(x[0].sub(x[0].k(1)))).eval(), nil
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
	x := vars(v)
	return x[0].k(1).div(x[0].k(1).add(x[1].div(x[0]))).eval(), nil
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
	x := vars(v)
	s := x[0].k(0)
	if v[1] != 0 {
		s = x[1].div(x[0]).sqrt()
	}
	return x[0].k(1).div(x[0].k(1).add(s)).eval(), nil
}

func k1Eval(v []float64) (eval, error) {
	if err := allPositive(v, []string{"sigma", "a", "y"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	return x[2].mul(x[0]).mul(x[1].k(math.Pi).mul(x[1]).sqrt()).eval(), nil
}

func criticalEval(v []float64) (eval, error) {
	if err := allPositive(v, []string{"kic", "sigma", "y"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	r := x[0].div(x[2].mul(x[1]))
	return r.mul(r).div(r.k(math.Pi)).eval(), nil
}

func cSIEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"c", "m"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:1], []string{"c"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	// C_SI = C 1e-3 (1e-6)^m. The derivative of (1e-6)^m for m is ln(1e-6) (1e-6)^m.
	f := math.Pow(1e-6, v[1])
	fm := x[1].chain(f, math.Log(1e-6)*f)
	return x[0].mul(x[0].k(1e-3)).mul(fm).eval(), nil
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
	x := vars(v)
	d := x[0].add(x[0].k(k).mul(x[2]).mul(x[1]))
	if d.v <= 0 {
		return eval{}, &Error{Kind: KindOutOfRange, Name: "loads"}
	}
	return x[3].div(d).eval(), nil
}

func sinesEval(v []float64) (eval, error) {
	return criterionEval(v, 3, []string{"tau_oct_a", "sigma_h_mean", "alpha", "beta"})
}

func crosslandEval(v []float64) (eval, error) {
	return criterionEval(v, 1, []string{"sqrt_j2_a", "sigma_h_max", "alpha", "beta"})
}

func sinesBetaEval(v []float64) (eval, error) {
	if err := allPositive(v, []string{"f"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	return x[0].k(2).sqrt().mul(x[0]).div(x[0].k(3)).eval(), nil
}

func crosslandAlphaEval(v []float64) (eval, error) {
	if err := allPositive(v, []string{"t", "f"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	t, f := x[0], x[1]
	return t.sub(f.div(f.k(3).sqrt())).div(f.div(f.k(3))).eval(), nil
}

// FatigueNotchFactor gives: Fatigue notch factor Kf = 1 + q (Kt - 1). kt at least 1, q from 0 to 1.
func FatigueNotchFactor(kt, q float64) (float64, error) {
	return first(notchFactorEval([]float64{kt, q}))
}

// FatigueNotchFactorU is the form with standard deviations (inputs independent).
func FatigueNotchFactorU(kt, q Measured) (Uncertain, error) {
	return measured(notchFactorEval, kt, q)
}

// FatigueNotchFactorPropagate is the form with correlated inputs and the gradient.
func FatigueNotchFactorPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(notchFactorEval, values, stdDevs, corr)
}

// NotchSensitivityPeterson gives: Notch sensitivity of Peterson, q = 1/(1 + a/r). r in m (above 0), a in m (0 or more).
func NotchSensitivityPeterson(r, a float64) (float64, error) {
	return first(petersonEval([]float64{r, a}))
}

// NotchSensitivityPetersonU is the form with standard deviations (inputs independent).
func NotchSensitivityPetersonU(r, a Measured) (Uncertain, error) {
	return measured(petersonEval, r, a)
}

// NotchSensitivityPetersonPropagate is the form with correlated inputs and the gradient.
func NotchSensitivityPetersonPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(petersonEval, values, stdDevs, corr)
}

// NotchSensitivityNeuber gives: Notch sensitivity of Neuber, q = 1/(1 + sqrt(rho/r)). r in m (above 0), rho in m (0 or more); at rho = 0 the derivative for rho is 0.
func NotchSensitivityNeuber(r, rho float64) (float64, error) {
	return first(neuberEval([]float64{r, rho}))
}

// NotchSensitivityNeuberU is the form with standard deviations (inputs independent).
func NotchSensitivityNeuberU(r, rho Measured) (Uncertain, error) {
	return measured(neuberEval, r, rho)
}

// NotchSensitivityNeuberPropagate is the form with correlated inputs and the gradient.
func NotchSensitivityNeuberPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(neuberEval, values, stdDevs, corr)
}

// ModeIStressIntensity gives: Mode I stress intensity K = Y sigma sqrt(pi a) in Pa sqrt(m). All arguments above 0.
func ModeIStressIntensity(sigma, a, y float64) (float64, error) {
	return first(k1Eval([]float64{sigma, a, y}))
}

// ModeIStressIntensityU is the form with standard deviations (inputs independent).
func ModeIStressIntensityU(sigma, a, y Measured) (Uncertain, error) {
	return measured(k1Eval, sigma, a, y)
}

// ModeIStressIntensityPropagate is the form with correlated inputs and the gradient.
func ModeIStressIntensityPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(k1Eval, values, stdDevs, corr)
}

// CriticalCrackLength gives: Critical crack length ac = (KIc/(Y sigma))^2/pi in m. All arguments above 0.
func CriticalCrackLength(kic, sigma, y float64) (float64, error) {
	return first(criticalEval([]float64{kic, sigma, y}))
}

// CriticalCrackLengthU is the form with standard deviations (inputs independent).
func CriticalCrackLengthU(kic, sigma, y Measured) (Uncertain, error) {
	return measured(criticalEval, kic, sigma, y)
}

// CriticalCrackLengthPropagate is the form with correlated inputs and the gradient.
func CriticalCrackLengthPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(criticalEval, values, stdDevs, corr)
}

// ParisCToSI gives: Converts the Paris coefficient C from mm per cycle and MPa sqrt(m) to SI: C 1e-3 (1e-6)^m. c above 0.
func ParisCToSI(c, m float64) (float64, error) {
	return first(cSIEval([]float64{c, m}))
}

// ParisCToSIU is the form with standard deviations (inputs independent).
func ParisCToSIU(c, m Measured) (Uncertain, error) {
	return measured(cSIEval, c, m)
}

// ParisCToSIPropagate is the form with correlated inputs and the gradient.
func ParisCToSIPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(cSIEval, values, stdDevs, corr)
}

// SinesCriterion gives: Safety factor of the Sines criterion, beta/(tauOctA + 3 alpha sigmaHMean).
func SinesCriterion(tauOctA, sigmaHMean, alpha, beta float64) (float64, error) {
	return first(sinesEval([]float64{tauOctA, sigmaHMean, alpha, beta}))
}

// SinesCriterionU is the form with standard deviations (inputs independent).
func SinesCriterionU(tauOctA, sigmaHMean, alpha, beta Measured) (Uncertain, error) {
	return measured(sinesEval, tauOctA, sigmaHMean, alpha, beta)
}

// SinesCriterionPropagate is the form with correlated inputs and the gradient.
func SinesCriterionPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(sinesEval, values, stdDevs, corr)
}

// CrosslandCriterion gives: Safety factor of the Crossland criterion, beta/(sqrtJ2A + alpha sigmaHMax).
func CrosslandCriterion(sqrtJ2A, sigmaHMax, alpha, beta float64) (float64, error) {
	return first(crosslandEval([]float64{sqrtJ2A, sigmaHMax, alpha, beta}))
}

// CrosslandCriterionU is the form with standard deviations (inputs independent).
func CrosslandCriterionU(sqrtJ2A, sigmaHMax, alpha, beta Measured) (Uncertain, error) {
	return measured(crosslandEval, sqrtJ2A, sigmaHMax, alpha, beta)
}

// CrosslandCriterionPropagate is the form with correlated inputs and the gradient.
func CrosslandCriterionPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(crosslandEval, values, stdDevs, corr)
}

// SinesBeta gives: Coefficient beta = sqrt(2) f/3 of the Sines criterion. f above 0 (Pa).
func SinesBeta(f float64) (float64, error) {
	return first(sinesBetaEval([]float64{f}))
}

// SinesBetaU is the form with standard deviations (inputs independent).
func SinesBetaU(f Measured) (Uncertain, error) {
	return measured(sinesBetaEval, f)
}

// SinesBetaPropagate is the form with correlated inputs and the gradient.
func SinesBetaPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(sinesBetaEval, values, stdDevs, corr)
}

// CrosslandAlpha gives: Coefficient alpha = (t - f/sqrt(3))/(f/3) of the Crossland criterion. t and f above 0 (Pa).
func CrosslandAlpha(t, f float64) (float64, error) {
	return first(crosslandAlphaEval([]float64{t, f}))
}

// CrosslandAlphaU is the form with standard deviations (inputs independent).
func CrosslandAlphaU(t, f Measured) (Uncertain, error) {
	return measured(crosslandAlphaEval, t, f)
}

// CrosslandAlphaPropagate is the form with correlated inputs and the gradient.
func CrosslandAlphaPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(crosslandAlphaEval, values, stdDevs, corr)
}
