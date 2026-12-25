package machdesign

import "math"

// EndType is the form of the ends of a helical spring.
type EndType int

// The forms of the ends. The numbers are the same as in the C header.
const (
	EndPlain EndType = iota
	EndPlainGround
	EndSquared
	EndSquaredGround
)

// EndHold tells how the ends of a spring are held for the surge frequency.
type EndHold int

// The ways to hold the ends. The numbers are the same as in the C header.
const (
	HoldBoth EndHold = iota
	HoldOneFree
)

func factorEval(v []float64) (eval, error) {
	if err := allPositive(v, []string{"c"}); err != nil {
		return eval{}, err
	}
	c := vars(v)[0]
	return c.k(2).mul(c).add(c.k(1)).div(c.k(2).mul(c)).eval(), nil
}

func rateExpr(g, d, dm, na dual) dual {
	return d.mul(d).mul(d).mul(d).mul(g).div(g.k(8).mul(dm).mul(dm).mul(dm).mul(na))
}

func stressEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"force", "d_mean", "d"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[1:], []string{"d_mean", "d"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	c := x[1].div(x[2])
	k := c.k(2).mul(c).add(c.k(1)).div(c.k(2).mul(c))
	return k.mul(c.k(8)).mul(x[0]).mul(x[1]).div(c.k(math.Pi).mul(x[2]).mul(x[2]).mul(x[2])).eval(), nil
}

func stressKEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"force", "d_mean", "d", "k"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[1:], []string{"d_mean", "d", "k"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	return x[3].mul(x[0].k(8)).mul(x[0]).mul(x[1]).div(x[0].k(math.Pi).mul(x[2]).mul(x[2]).mul(x[2])).eval(), nil
}

func rateEval(v []float64) (eval, error) {
	if err := allPositive(v, []string{"g", "d", "d_mean", "na"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	return rateExpr(x[0], x[1], x[2], x[3]).eval(), nil
}

func activeEval(end EndType, v []float64) (eval, error) {
	if err := checkFinite(v, []string{"nt"}); err != nil {
		return eval{}, err
	}
	if end < EndPlain || end > EndSquaredGround {
		return eval{}, &Error{Kind: KindOutOfRange, Name: "end_type"}
	}
	drop := [...]float64{0, 1, 2, 2}[end]
	if v[0]-drop <= 0 {
		return eval{}, &Error{Kind: KindOutOfRange, Name: "nt"}
	}
	nt := vars(v)[0]
	return nt.sub(nt.k(drop)).eval(), nil
}

func solidEval(end EndType, v []float64) (eval, error) {
	if err := checkFinite(v, []string{"d", "nt"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:1], []string{"d"}); err != nil {
		return eval{}, err
	}
	if end < EndPlain || end > EndSquaredGround {
		return eval{}, &Error{Kind: KindOutOfRange, Name: "end_type"}
	}
	add := [...]float64{1, 0, 1, 0}[end]
	if v[1]+add <= 0 {
		return eval{}, &Error{Kind: KindOutOfRange, Name: "nt"}
	}
	x := vars(v)
	return x[0].mul(x[1].add(x[0].k(add))).eval(), nil
}

func surgeEval(hold EndHold, v []float64) (eval, error) {
	if err := allPositive(v, []string{"g", "d", "d_mean", "na", "rho"}); err != nil {
		return eval{}, err
	}
	if hold < HoldBoth || hold > HoldOneFree {
		return eval{}, &Error{Kind: KindOutOfRange, Name: "hold"}
	}
	x := vars(v)
	k := rateExpr(x[0], x[1], x[2], x[3])
	m := x[0].k(math.Pi * math.Pi).mul(x[1]).mul(x[1]).mul(x[2]).mul(x[3]).mul(x[4]).div(x[0].k(4))
	div := [...]float64{2, 4}[hold]
	return k.div(m).sqrt().div(x[0].k(div)).eval(), nil
}

func first(e eval, err error) (float64, error) { return e.value, err }

// HelicalSpringDirectShearFactor gives K = (2 C + 1) / (2 C) for C = D / d above 0.
func HelicalSpringDirectShearFactor(c float64) (float64, error) {
	return first(factorEval([]float64{c}))
}

// HelicalSpringStress gives the shear stress in Pa. force in N, dMean and d in m (above 0).
func HelicalSpringStress(force, dMean, d float64) (float64, error) {
	return first(stressEval([]float64{force, dMean, d}))
}

// HelicalSpringStressK gives the shear stress in Pa with the factor k of the caller (above 0).
func HelicalSpringStressK(force, dMean, d, k float64) (float64, error) {
	return first(stressKEval([]float64{force, dMean, d, k}))
}

// HelicalSpringRate gives the rate in N/m. g in Pa, d and dMean in m, na the active coils.
func HelicalSpringRate(g, d, dMean, na float64) (float64, error) {
	return first(rateEval([]float64{g, d, dMean, na}))
}

// HelicalSpringActiveCoils gives the active coils for the total coils nt.
func HelicalSpringActiveCoils(end EndType, nt float64) (float64, error) {
	return first(activeEval(end, []float64{nt}))
}

// HelicalSpringSolidLength gives the solid length in m for the wire diameter d (m) and total coils nt.
func HelicalSpringSolidLength(end EndType, d, nt float64) (float64, error) {
	return first(solidEval(end, []float64{d, nt}))
}

// HelicalSpringSurgeFrequency gives the surge frequency in Hz. rho in kg/m^3.
func HelicalSpringSurgeFrequency(hold EndHold, g, d, dMean, na, rho float64) (float64, error) {
	return first(surgeEval(hold, []float64{g, d, dMean, na, rho}))
}

// HelicalSpringDirectShearFactorU is the form with standard deviations (inputs independent).
func HelicalSpringDirectShearFactorU(c Measured) (Uncertain, error) {
	return measured(factorEval, c)
}

// HelicalSpringDirectShearFactorPropagate is the form with correlated inputs and the gradient.
func HelicalSpringDirectShearFactorPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(factorEval, values, stdDevs, corr)
}

// HelicalSpringStressU is the form with standard deviations (inputs independent).
func HelicalSpringStressU(force, dMean, d Measured) (Uncertain, error) {
	return measured(stressEval, force, dMean, d)
}

// HelicalSpringStressPropagate is the form with correlated inputs and the gradient.
func HelicalSpringStressPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(stressEval, values, stdDevs, corr)
}

// HelicalSpringStressKU is the form with standard deviations (inputs independent).
func HelicalSpringStressKU(force, dMean, d, k Measured) (Uncertain, error) {
	return measured(stressKEval, force, dMean, d, k)
}

// HelicalSpringStressKPropagate is the form with correlated inputs and the gradient.
func HelicalSpringStressKPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(stressKEval, values, stdDevs, corr)
}

// HelicalSpringRateU is the form with standard deviations (inputs independent).
func HelicalSpringRateU(g, d, dMean, na Measured) (Uncertain, error) {
	return measured(rateEval, g, d, dMean, na)
}

// HelicalSpringRatePropagate is the form with correlated inputs and the gradient.
func HelicalSpringRatePropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(rateEval, values, stdDevs, corr)
}
