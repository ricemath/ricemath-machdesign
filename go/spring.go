package machdesign

import "math"

// Helical compression springs: shear stress, rate, solid length and surge
// frequency. Units are SI: forces in N, lengths in m, g (shear modulus) in Pa,
// rho in kg/m^3, frequencies in Hz. dMean is the mean coil diameter D, d the
// wire diameter, and C = D / d.

// EndType is the form of the ends of a spring.
type EndType int

// The forms of the ends of a spring. The numbers match the C library.
const (
	EndPlain EndType = iota
	EndPlainGround
	EndSquared
	EndSquaredGround
)

// EndHold tells how the ends of a spring are held for the surge frequency.
type EndHold int

// The holds of a spring. The numbers match the C library.
const (
	HoldBothHeld EndHold = iota
	HoldOneFree
)

func factorEval(v []float64) (eval, error) {
	names := []string{"c"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v, names); err != nil {
		return eval{}, err
	}
	c := dvars(v)[0]
	return c.mul(c.k(2)).add(c.k(1)).div(c.mul(c.k(2))).eval(), nil
}

// HelicalSpringDirectShearFactor gives K = (2 C + 1) / (2 C) of a helical
// spring, with C = D / d above 0.
func HelicalSpringDirectShearFactor(c float64) (float64, error) {
	e, err := factorEval([]float64{c})
	return e.value, err
}

// HelicalSpringDirectShearFactorPropagate is the form with correlated inputs.
// A nil correlation means independent inputs.
func HelicalSpringDirectShearFactorPropagate(values, stdDevs [1]float64, correlation [][]float64) (Propagated, error) {
	e, err := factorEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// HelicalSpringDirectShearFactorU is the form with a standard deviation (inputs independent).
func HelicalSpringDirectShearFactorU(c Measured) (Uncertain, error) { return uForm(factorEval, c) }

func stressEval(v []float64) (eval, error) {
	names := []string{"force", "d_mean", "d"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[1:], names[1:]); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	c := x[1].div(x[2])
	k := c.mul(c.k(2)).add(c.k(1)).div(c.mul(c.k(2)))
	den := x[2].mul(x[2]).mul(x[2]).mul(x[0].k(math.Pi))
	return k.mul(x[0].k(8)).mul(x[0]).mul(x[1]).div(den).eval(), nil
}

// HelicalSpringStress gives tau = K 8 F D / (pi d^3) with the direct shear
// factor K. force in N, dMean and d in m (above 0). The result is in Pa.
func HelicalSpringStress(force, dMean, d float64) (float64, error) {
	e, err := stressEval([]float64{force, dMean, d})
	return e.value, err
}

// HelicalSpringStressPropagate is the form with correlated inputs (force, d_mean, d).
func HelicalSpringStressPropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	e, err := stressEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// HelicalSpringStressU is the form with standard deviations (inputs independent).
func HelicalSpringStressU(force, dMean, d Measured) (Uncertain, error) {
	return uForm(stressEval, force, dMean, d)
}

func stressKEval(v []float64) (eval, error) {
	names := []string{"force", "d_mean", "d", "k"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[1:], names[1:]); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	den := x[2].mul(x[2]).mul(x[2]).mul(x[0].k(math.Pi))
	return x[3].mul(x[0].k(8)).mul(x[0]).mul(x[1]).div(den).eval(), nil
}

// HelicalSpringStressK gives tau = K 8 F D / (pi d^3) with a factor k of the
// caller. k has no default. Units as in HelicalSpringStress.
func HelicalSpringStressK(force, dMean, d, k float64) (float64, error) {
	e, err := stressKEval([]float64{force, dMean, d, k})
	return e.value, err
}

// HelicalSpringStressKPropagate is the form with correlated inputs (force, d_mean, d, k).
func HelicalSpringStressKPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := stressKEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// HelicalSpringStressKU is the form with standard deviations (inputs independent).
func HelicalSpringStressKU(force, dMean, d, k Measured) (Uncertain, error) {
	return uForm(stressKEval, force, dMean, d, k)
}

func rateExpr(g, d, dm, na dual) dual {
	num := d.mul(d).mul(d).mul(d).mul(g)
	den := g.k(8).mul(dm).mul(dm).mul(dm).mul(na)
	return num.div(den)
}

func rateEval(v []float64) (eval, error) {
	names := []string{"g", "d", "d_mean", "na"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v, names); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return rateExpr(x[0], x[1], x[2], x[3]).eval(), nil
}

// HelicalSpringRate gives k = d^4 G / (8 D^3 Na) in N/m. g in Pa, d and dMean
// in m, na (active coils) above 0.
func HelicalSpringRate(g, d, dMean, na float64) (float64, error) {
	e, err := rateEval([]float64{g, d, dMean, na})
	return e.value, err
}

// HelicalSpringRatePropagate is the form with correlated inputs (g, d, d_mean, na).
func HelicalSpringRatePropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := rateEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// HelicalSpringRateU is the form with standard deviations (inputs independent).
func HelicalSpringRateU(g, d, dMean, na Measured) (Uncertain, error) {
	return uForm(rateEval, g, d, dMean, na)
}

// HelicalSpringActiveCoils gives the active coils Na from the total coils nt
// and the form of the ends.
func HelicalSpringActiveCoils(end EndType, nt float64) (float64, error) {
	if math.IsNaN(nt) || math.IsInf(nt, 0) {
		return 0, notFinite("nt")
	}
	drop := 0.0
	switch end {
	case EndPlainGround:
		drop = 1
	case EndSquared, EndSquaredGround:
		drop = 2
	}
	if nt-drop <= 0 {
		return 0, outOfRange("nt")
	}
	return nt - drop, nil
}

// HelicalSpringSolidLength gives the solid length in m from the wire diameter
// d (above 0) and the total coils nt.
func HelicalSpringSolidLength(end EndType, d, nt float64) (float64, error) {
	if err := checkFinite([]float64{d, nt}, []string{"d", "nt"}); err != nil {
		return 0, err
	}
	if d <= 0 {
		return 0, outOfRange("d")
	}
	add := 1.0
	if end == EndPlainGround || end == EndSquaredGround {
		add = 0
	}
	if nt+add <= 0 {
		return 0, outOfRange("nt")
	}
	return d * (nt + add), nil
}

// HelicalSpringSurgeFrequency gives the first surge frequency in Hz.
// rho is in kg/m^3.
func HelicalSpringSurgeFrequency(hold EndHold, g, d, dMean, na, rho float64) (float64, error) {
	v := []float64{g, d, dMean, na, rho}
	names := []string{"g", "d", "d_mean", "na", "rho"}
	if err := checkFinite(v, names); err != nil {
		return 0, err
	}
	if err := allPositive(v, names); err != nil {
		return 0, err
	}
	x := dvars(v)
	k := rateExpr(x[0], x[1], x[2], x[3])
	m := x[0].k(math.Pi * math.Pi).mul(x[1]).mul(x[1]).mul(x[2]).mul(x[3]).mul(x[4]).div(x[0].k(4))
	div := 2.0
	if hold == HoldOneFree {
		div = 4
	}
	return k.div(m).sqrt().div(x[0].k(div)).v, nil
}
