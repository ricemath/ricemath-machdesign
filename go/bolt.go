package machdesign

import "math"

// Bolt stiffness, clamped member stiffness and the load on a bolted joint.
// Units are SI: forces in N, lengths in m, areas in m^2, stiffness in N/m,
// stresses in Pa. The clamped members are cones with the half angle
// Settings.ConeHalfAngle (30 degrees by default, range 20 to 45 degrees).

// MaxLayers is the largest number of layers of the clamped members.
const MaxLayers = 8

// ClampedInputs is the number of inputs of the clamped member stiffness: d, d_w,
// the thickness of each layer and the modulus of each layer.
const ClampedInputs = 2 + 2*MaxLayers

// Layer is one layer of the clamped members: thickness in m, e (Young's modulus) in Pa.
type Layer struct {
	Thickness, E float64
}

// MeasuredLayer is a Layer with standard deviations.
type MeasuredLayer struct {
	Thickness, E Measured
}

func boltEval(v []float64) (eval, error) {
	names := []string{"ad", "at", "e", "l_t", "l_d"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:3], names[:3]); err != nil {
		return eval{}, err
	}
	if v[3] < 0 || v[4] < 0 || v[3]+v[4] <= 0 {
		return eval{}, outOfRange("l_t")
	}
	x := dvars(v)
	return x[0].mul(x[1]).mul(x[2]).div(x[0].mul(x[3]).add(x[1].mul(x[4]))).eval(), nil
}

// BoltStiffness gives kb = Ad At E / (Ad lT + At lD) in N/m. ad (shank area),
// at (thread area) and e are above 0; lT (threaded length of the grip) and lD
// (shank length of the grip) are not negative and not both 0.
func BoltStiffness(ad, at, e, lT, lD float64) (float64, error) {
	ev, err := boltEval([]float64{ad, at, e, lT, lD})
	return nanFree(ev.value, err)
}

// BoltStiffnessPropagate is the form with correlated inputs (ad, at, e, l_t, l_d).
func BoltStiffnessPropagate(values, stdDevs [5]float64, correlation [][]float64) (Propagated, error) {
	ev, err := boltEval(values[:])
	return propagate(ev, err, stdDevs[:], correlation)
}

// BoltStiffnessU is the form with standard deviations (inputs independent).
func BoltStiffnessU(ad, at, e, lT, lD Measured) (Uncertain, error) {
	return uForm(boltEval, ad, at, e, lT, lD)
}

func clampedEval(s Settings, n int, v []float64) (eval, error) {
	if err := s.Validate(); err != nil {
		return eval{}, &Error{Kind: KindBadSetting, Argument: "cone_half_angle"}
	}
	if n == 0 || n > MaxLayers {
		return eval{}, outOfRange("layers")
	}
	if err := allPositive(v[:2], []string{"d", "d_w"}); err != nil {
		return eval{}, err
	}
	if v[1] <= v[0] {
		return eval{}, outOfRange("d_w")
	}
	for i := 0; i < n; i++ {
		if err := allPositive(v[2+i:3+i], []string{"thickness"}); err != nil {
			return eval{}, err
		}
		if err := allPositive(v[2+MaxLayers+i:3+MaxLayers+i], []string{"e"}); err != nil {
			return eval{}, err
		}
	}
	all := append(append([]float64(nil), v...), s.ConeHalfAngle.value)
	x := dvars(all)
	d, dw, tn := x[0], x[1], x[ClampedInputs].tan()
	total := d.k(0)
	for i := 0; i < n; i++ {
		total = total.add(x[2+i])
	}
	half := total.div(d.k(2))
	// One part of a layer: it enters the cone at depth z0 and ends at z1; only the part before the middle counts.
	part := func(z0, z1 dual) (dual, dual, bool) {
		if z0.v >= half.v {
			return dual{}, dual{}, false
		}
		end := half
		if z1.v <= half.v {
			end = z1
		}
		return z0, end.sub(z0), true
	}
	compliance := d.k(0)
	z0 := d.k(0)
	for i := 0; i < n; i++ {
		t, e := x[2+i], x[2+MaxLayers+i]
		z1 := z0.add(t)
		type span struct{ z0, z1 dual }
		for _, sp := range []span{{z0, z1}, {total.sub(z1), total.sub(z0)}} {
			enter, th, ok := part(sp.z0, sp.z1)
			if !ok {
				continue
			}
			bigD := dw.add(d.k(2).mul(enter).mul(tn))
			x2 := d.k(2).mul(th).mul(tn).add(bigD)
			ratio := x2.sub(d).mul(bigD.add(d)).div(x2.add(d).mul(bigD.sub(d)))
			k := tn.mul(d.k(math.Pi)).mul(e).mul(d).div(ratio.ln())
			compliance = compliance.add(k.inv())
		}
		z0 = z1
	}
	return compliance.inv().eval(), nil
}

func pack(layers []Layer) (int, []float64, error) {
	if len(layers) == 0 || len(layers) > MaxLayers {
		return 0, nil, outOfRange("layers")
	}
	v := make([]float64, ClampedInputs)
	for i := range v {
		v[i] = 1
	}
	for i, l := range layers {
		v[2+i] = l.Thickness
		v[2+MaxLayers+i] = l.E
	}
	return len(layers), v, nil
}

// ClampedMemberStiffnessWith gives the stiffness of the clamped members in N/m
// with the settings of the caller. d (bolt diameter) and dW (washer face
// diameter, above d) are in m; layers has 1 to 8 entries.
func ClampedMemberStiffnessWith(s Settings, d, dW float64, layers []Layer) (float64, error) {
	n, v, err := pack(layers)
	if err != nil {
		return 0, err
	}
	v[0], v[1] = d, dW
	ev, err := clampedEval(s, n, v)
	return nanFree(ev.value, err)
}

// ClampedMemberStiffness is ClampedMemberStiffnessWith with the default settings.
func ClampedMemberStiffness(d, dW float64, layers []Layer) (float64, error) {
	return ClampedMemberStiffnessWith(DefaultSettings(), d, dW, layers)
}

// ClampedMemberStiffnessPropagate is the form with correlated inputs. n is the
// number of layers; the inputs are d, d_w, the thickness of the 8 layers and the
// modulus of the 8 layers (entries after n are not used). A nil correlation
// means independent inputs. The angle of the settings is a further input.
func ClampedMemberStiffnessPropagate(s Settings, n int, values, stdDevs [ClampedInputs]float64, correlation [][]float64) (Propagated, error) {
	ev, err := clampedEval(s, n, values[:])
	if err != nil {
		return Propagated{}, err
	}
	sd := append(append([]float64(nil), stdDevs[:]...), s.ConeHalfAngle.stdDev)
	if correlation != nil && len(correlation) != ClampedInputs {
		return Propagated{}, badCorr("is not square with the size of the inputs")
	}
	r := make([][]float64, ClampedInputs+1)
	for i := range r {
		r[i] = make([]float64, ClampedInputs+1)
	}
	r[ClampedInputs][ClampedInputs] = 1
	for i := 0; i < ClampedInputs; i++ {
		for j := 0; j < ClampedInputs; j++ {
			switch {
			case correlation == nil && i == j:
				r[i][j] = 1
			case correlation != nil && len(correlation[i]) == ClampedInputs:
				r[i][j] = correlation[i][j]
			case correlation != nil:
				return Propagated{}, badCorr("is not square with the size of the inputs")
			}
		}
	}
	p, err := finish(ev, sd, r)
	if err != nil {
		return Propagated{}, err
	}
	p.Gradient = p.Gradient[:ClampedInputs]
	return p, nil
}

// ClampedMemberStiffnessU is the form with standard deviations (inputs independent).
func ClampedMemberStiffnessU(s Settings, d, dW Measured, layers []MeasuredLayer) (Uncertain, error) {
	if len(layers) == 0 || len(layers) > MaxLayers {
		return Uncertain{}, outOfRange("layers")
	}
	var v, sd [ClampedInputs]float64
	for i := range v {
		v[i] = 1
	}
	v[0], v[1], sd[0], sd[1] = d.value, dW.value, d.stdDev, dW.stdDev
	for i, l := range layers {
		v[2+i], sd[2+i] = l.Thickness.value, l.Thickness.stdDev
		v[2+MaxLayers+i], sd[2+MaxLayers+i] = l.E.value, l.E.stdDev
	}
	p, err := ClampedMemberStiffnessPropagate(s, len(layers), v, sd, nil)
	return p.Output, err
}

// BoltedJointResult is the result of BoltedJoint. All fields are numbers.
type BoltedJointResult struct {
	// C is the joint constant kb / (kb + km).
	C float64
	// SeparationFactor is the load factor against separation (infinite with no outside load).
	SeparationFactor float64
	// BoltStress is the stress in the bolt in Pa.
	BoltStress float64
	// ProofFactor is the safety factor against the proof load.
	ProofFactor float64
	// LoadFactor is the safety factor of the outside load (infinite with no outside load).
	LoadFactor float64
}

// BoltedJointPropagated is the result of BoltedJointPropagate.
type BoltedJointPropagated struct {
	C, SeparationFactor, BoltStress, ProofFactor, LoadFactor Propagated
}

// BoltedJointUncertain is the result of BoltedJointU.
type BoltedJointUncertain struct {
	C, SeparationFactor, BoltStress, ProofFactor, LoadFactor Uncertain
}

func jointEval(nBolts uint32, v []float64) ([5]eval, error) {
	names := []string{"kb", "km", "fi", "p", "at", "sp"}
	var out [5]eval
	if err := checkFinite(v, names); err != nil {
		return out, err
	}
	if err := allPositive([]float64{v[0], v[1], v[4], v[5]}, []string{"kb", "km", "at", "sp"}); err != nil {
		return out, err
	}
	if v[2] < 0 {
		return out, outOfRange("fi")
	}
	if v[3] < 0 || nBolts == 0 {
		return out, outOfRange("p")
	}
	x := dvars(v)
	kb, km, fi, at, sp := x[0], x[1], x[2], x[4], x[5]
	p := x[3].div(kb.k(float64(nBolts)))
	c := kb.div(kb.add(km))
	one := kb.k(1)
	load := c.mul(p).add(fi)
	out[0] = c.eval()
	out[1] = fi.div(p.mul(one.sub(c))).eval()
	out[2] = load.div(at).eval()
	out[3] = sp.mul(at).div(load).eval()
	out[4] = sp.mul(at).sub(fi).div(c.mul(p)).eval()
	return out, nil
}

// BoltedJoint gives the joint constant and the factors of a bolted joint with
// nBolts bolts that share the outside load p (N) equally. kb and km are in N/m,
// fi (preload) in N, at in m^2 and sp (proof strength) in Pa.
func BoltedJoint(kb, km, fi, p, at, sp float64, nBolts uint32) (BoltedJointResult, error) {
	r, err := jointEval(nBolts, []float64{kb, km, fi, p, at, sp})
	if err != nil {
		return BoltedJointResult{}, err
	}
	return BoltedJointResult{r[0].value, r[1].value, r[2].value, r[3].value, r[4].value}, nil
}

// BoltedJointPropagate is the form with correlated inputs (kb, km, fi, p, at, sp).
func BoltedJointPropagate(nBolts uint32, values, stdDevs [6]float64, correlation [][]float64) (BoltedJointPropagated, error) {
	r, err := jointEval(nBolts, values[:])
	if err != nil {
		return BoltedJointPropagated{}, err
	}
	var out [5]Propagated
	for i := range r {
		if out[i], err = finish(r[i], stdDevs[:], correlation); err != nil {
			return BoltedJointPropagated{}, err
		}
	}
	return BoltedJointPropagated{out[0], out[1], out[2], out[3], out[4]}, nil
}

// BoltedJointU is the form with standard deviations (inputs independent).
func BoltedJointU(kb, km, fi, p, at, sp Measured, nBolts uint32) (BoltedJointUncertain, error) {
	in := []Measured{kb, km, fi, p, at, sp}
	var v, s [6]float64
	for i, m := range in {
		v[i], s[i] = m.value, m.stdDev
	}
	q, err := BoltedJointPropagate(nBolts, v, s, nil)
	if err != nil {
		return BoltedJointUncertain{}, err
	}
	return BoltedJointUncertain{q.C.Output, q.SeparationFactor.Output, q.BoltStress.Output, q.ProofFactor.Output, q.LoadFactor.Output}, nil
}

func torqueEval(v []float64) (eval, error) {
	names := []string{"k", "d", "force"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v, names); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return x[0].mul(x[1]).mul(x[2]).eval(), nil
}

// BoltTorque gives T = K d F in N m. k (nut factor), d (nominal diameter, m)
// and force (preload, N) are above 0.
func BoltTorque(k, d, force float64) (float64, error) {
	ev, err := torqueEval([]float64{k, d, force})
	return nanFree(ev.value, err)
}

// BoltTorquePropagate is the form with correlated inputs (k, d, force).
func BoltTorquePropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	ev, err := torqueEval(values[:])
	return propagate(ev, err, stdDevs[:], correlation)
}

// BoltTorqueU is the form with standard deviations (inputs independent).
func BoltTorqueU(k, d, force Measured) (Uncertain, error) {
	return uForm(torqueEval, k, d, force)
}
