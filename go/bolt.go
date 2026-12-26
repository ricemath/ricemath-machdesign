package machdesign

// BoltedJoint is the result of BoltedJoint: the joint constant, the factors and the bolt stress (Pa).
type BoltedJointResult[T any] struct{ C, SeparationFactor, BoltStress, ProofFactor, LoadFactor T }

func boltEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"ad", "at", "e", "l_t", "l_d"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:3], []string{"ad", "at", "e"}); err != nil {
		return eval{}, err
	}
	if v[3] < 0 || v[4] < 0 || v[3]+v[4] <= 0 {
		return eval{}, &Error{Kind: KindOutOfRange, Name: "l_t"}
	}
	x := vars(v)
	return x[0].mul(x[1]).mul(x[2]).div(x[0].mul(x[3]).add(x[1].mul(x[4]))).eval(), nil
}

func torqueEval(v []float64) (eval, error) {
	if err := allPositive(v, []string{"k", "d", "force"}); err != nil {
		return eval{}, err
	}
	x := vars(v)
	return x[0].mul(x[1]).mul(x[2]).eval(), nil
}

func jointEvals(nBolts uint32, v []float64) ([]eval, error) {
	if err := checkFinite(v, []string{"kb", "km", "fi", "p", "at", "sp"}); err != nil {
		return nil, err
	}
	if err := allPositive([]float64{v[0], v[1], v[4], v[5]}, []string{"kb", "km", "at", "sp"}); err != nil {
		return nil, err
	}
	if v[2] < 0 {
		return nil, &Error{Kind: KindOutOfRange, Name: "fi"}
	}
	if v[3] < 0 || nBolts == 0 {
		return nil, &Error{Kind: KindOutOfRange, Name: "p"}
	}
	x := vars(v)
	kb, km, fi, at, sp := x[0], x[1], x[2], x[4], x[5]
	p := x[3].div(x[3].k(float64(nBolts)))
	c := kb.div(kb.add(km))
	one := kb.k(1)
	load := c.mul(p).add(fi)
	return []eval{
		c.eval(),
		fi.div(p.mul(one.sub(c))).eval(),
		load.div(at).eval(),
		sp.mul(at).div(load).eval(),
		sp.mul(at).sub(fi).div(c.mul(p)).eval(),
	}, nil
}

// BoltStiffness gives the bolt stiffness in N/m. ad, at in m^2, e in Pa, lT and lD in m (lT + lD above 0).
func BoltStiffness(ad, at, e, lT, lD float64) (float64, error) {
	return first(boltEval([]float64{ad, at, e, lT, lD}))
}

// BoltStiffnessU is the form with standard deviations (inputs independent).
func BoltStiffnessU(ad, at, e, lT, lD Measured) (Uncertain, error) {
	return measured(boltEval, ad, at, e, lT, lD)
}

// BoltStiffnessPropagate is the form with correlated inputs and the gradient.
func BoltStiffnessPropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(boltEval, values, stdDevs, corr)
}

// BoltTorque gives the torque in N m: T = K d F. k has no unit, d in m, force in N (all above 0).
func BoltTorque(k, d, force float64) (float64, error) {
	return first(torqueEval([]float64{k, d, force}))
}

// BoltTorqueU is the form with standard deviations (inputs independent).
func BoltTorqueU(k, d, force Measured) (Uncertain, error) {
	return measured(torqueEval, k, d, force)
}

// BoltTorquePropagate is the form with correlated inputs and the gradient.
func BoltTorquePropagate(values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return propagate(torqueEval, values, stdDevs, corr)
}

// BoltedJoint gives the load of a bolted joint. kb, km in N/m, fi and p in N (p is the total load for nBolts
// bolts), at in m^2, sp in Pa.
func BoltedJoint(kb, km, fi, p, at, sp float64, nBolts uint32) (BoltedJointResult[float64], error) {
	o, err := outputs(jointEvals(nBolts, []float64{kb, km, fi, p, at, sp}))
	if err != nil {
		return BoltedJointResult[float64]{}, err
	}
	return BoltedJointResult[float64]{o[0], o[1], o[2], o[3], o[4]}, nil
}

// BoltedJointPropagate is the form with correlated inputs. Inputs: kb, km, fi, p, at, sp.
func BoltedJointPropagate(nBolts uint32, values, stdDevs []float64, corr [][]float64) (BoltedJointResult[Propagated], error) {
	p, err := propagateAll(func(v []float64) ([]eval, error) { return jointEvals(nBolts, v) }, values, stdDevs, corr)
	if err != nil {
		return BoltedJointResult[Propagated]{}, err
	}
	return BoltedJointResult[Propagated]{p[0], p[1], p[2], p[3], p[4]}, nil
}

// BoltedJointU is the form with standard deviations (inputs independent).
func BoltedJointU(kb, km, fi, p, at, sp Measured, nBolts uint32) (BoltedJointResult[Uncertain], error) {
	in := []Measured{kb, km, fi, p, at, sp}
	v, s := make([]float64, 6), make([]float64, 6)
	for i, m := range in {
		v[i], s[i] = m.Value, m.StdDev
	}
	q, err := BoltedJointPropagate(nBolts, v, s, nil)
	if err != nil {
		return BoltedJointResult[Uncertain]{}, err
	}
	return BoltedJointResult[Uncertain]{q.C.Output, q.SeparationFactor.Output, q.BoltStress.Output, q.ProofFactor.Output, q.LoadFactor.Output}, nil
}
