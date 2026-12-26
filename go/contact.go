package machdesign

import "math"

// HertzSphere is the result of HertzSphereContact: a (m), pMax (Pa), approach (m).
type HertzSphere[T any] struct{ A, PMax, Approach T }

// HertzCylinder is the result of HertzCylinderContact: b (m), pMax (Pa).
type HertzCylinder[T any] struct{ B, PMax T }

// Flat is the diameter of a flat body (a body with no curve).
var Flat = math.Inf(1)

var contactNames = []string{"force", "e1", "nu1", "d1", "e2", "nu2", "d2"}

// pair gives 1/E* and 1/d of the two bodies, with the input checks.
func pair(x []dual) (dual, dual, error) {
	v := make([]float64, len(x))
	for i := range x {
		v[i] = x[i].v
	}
	if err := checkFinite(v[:3], contactNames[:3]); err != nil {
		return dual{}, dual{}, err
	}
	if math.IsNaN(v[3]) || math.IsNaN(v[6]) {
		return dual{}, dual{}, &Error{Kind: KindNotFinite, Name: "d1"}
	}
	if err := checkFinite(v[4:6], contactNames[4:6]); err != nil {
		return dual{}, dual{}, err
	}
	if err := allPositive([]float64{v[0], v[1], v[4]}, []string{"force", "e1", "e2"}); err != nil {
		return dual{}, dual{}, err
	}
	for _, c := range []struct {
		nu   float64
		name string
	}{{v[2], "nu1"}, {v[5], "nu2"}} {
		if c.nu <= -1 || c.nu > 0.5 {
			return dual{}, dual{}, &Error{Kind: KindOutOfRange, Name: c.name}
		}
	}
	one := x[0].k(1)
	u := one.sub(x[2].mul(x[2])).div(x[1]).add(one.sub(x[5].mul(x[5])).div(x[4]))
	invD := func(d dual, name string) (dual, error) {
		switch {
		case math.IsInf(d.v, 1):
			return d.k(0), nil
		case d.v == 0 || math.IsInf(d.v, 0):
			return dual{}, &Error{Kind: KindOutOfRange, Name: name}
		}
		return d.inv(), nil
	}
	a, err := invD(x[3], "d1")
	if err != nil {
		return dual{}, dual{}, err
	}
	b, err := invD(x[6], "d2")
	if err != nil {
		return dual{}, dual{}, err
	}
	w := a.add(b)
	if w.v <= 0 {
		return dual{}, dual{}, &Error{Kind: KindOutOfRange, Name: "d1"}
	}
	return u, w, nil
}

func sphereEvals(v []float64) ([]eval, error) {
	x := vars(v)
	u, w, err := pair(x)
	if err != nil {
		return nil, err
	}
	f := x[0]
	a := f.k(3).mul(f).mul(u).div(f.k(8).mul(w)).pow(1.0 / 3.0)
	p := f.k(3).mul(f).div(f.k(2 * math.Pi).mul(a).mul(a))
	ap := f.k(2).mul(a).mul(a).mul(w)
	return []eval{a.eval(), p.eval(), ap.eval()}, nil
}

func cylinderEvals(v []float64) ([]eval, error) {
	if err := allPositive(v[7:8], []string{"length"}); err != nil {
		return nil, err
	}
	x := vars(v)
	u, w, err := pair(x)
	if err != nil {
		return nil, err
	}
	f, l := x[0], x[7]
	b := f.k(2).mul(f).mul(u).div(f.k(math.Pi).mul(l).mul(w)).sqrt()
	p := f.k(2).mul(f).div(f.k(math.Pi).mul(b).mul(l))
	return []eval{b.eval(), p.eval()}, nil
}

func outputs(es []eval, err error) ([]float64, error) {
	if err != nil {
		return nil, err
	}
	out := make([]float64, len(es))
	for i, e := range es {
		out[i] = e.value
	}
	return out, nil
}

func propagateAll(f func([]float64) ([]eval, error), values, stdDevs []float64, corr [][]float64) ([]Propagated, error) {
	es, err := f(values)
	if err != nil {
		return nil, err
	}
	out := make([]Propagated, len(es))
	for i, e := range es {
		if out[i], err = finish(e, stdDevs, corr); err != nil {
			return nil, err
		}
	}
	return out, nil
}

func diam(d *Measured) (float64, float64) {
	if d == nil {
		return Flat, 0
	}
	return d.Value, d.StdDev
}

// HertzSphereContact gives the contact of two spheres. force in N, e in Pa, nu without unit (above -1, at most 0.5),
// d in m (Flat for a flat body, negative for a socket).
func HertzSphereContact(force, e1, nu1, d1, e2, nu2, d2 float64) (HertzSphere[float64], error) {
	o, err := outputs(sphereEvals([]float64{force, e1, nu1, d1, e2, nu2, d2}))
	if err != nil {
		return HertzSphere[float64]{}, err
	}
	return HertzSphere[float64]{o[0], o[1], o[2]}, nil
}

// HertzSphereContactPropagate is the form with correlated inputs. Inputs: force, e1, nu1, d1, e2, nu2, d2.
func HertzSphereContactPropagate(values, stdDevs []float64, corr [][]float64) (HertzSphere[Propagated], error) {
	p, err := propagateAll(sphereEvals, values, stdDevs, corr)
	if err != nil {
		return HertzSphere[Propagated]{}, err
	}
	return HertzSphere[Propagated]{p[0], p[1], p[2]}, nil
}

// HertzSphereContactU is the form with standard deviations (inputs independent). A nil diameter is a flat body.
func HertzSphereContactU(force, e1, nu1 Measured, d1 *Measured, e2, nu2 Measured, d2 *Measured) (HertzSphere[Uncertain], error) {
	d1v, d1s := diam(d1)
	d2v, d2s := diam(d2)
	p, err := propagateAll(sphereEvals,
		[]float64{force.Value, e1.Value, nu1.Value, d1v, e2.Value, nu2.Value, d2v},
		[]float64{force.StdDev, e1.StdDev, nu1.StdDev, d1s, e2.StdDev, nu2.StdDev, d2s}, nil)
	if err != nil {
		return HertzSphere[Uncertain]{}, err
	}
	return HertzSphere[Uncertain]{p[0].Output, p[1].Output, p[2].Output}, nil
}

// HertzCylinderContact gives the contact of two parallel cylinders of length (m, above 0).
func HertzCylinderContact(force, e1, nu1, d1, e2, nu2, d2, length float64) (HertzCylinder[float64], error) {
	o, err := outputs(cylinderEvals([]float64{force, e1, nu1, d1, e2, nu2, d2, length}))
	if err != nil {
		return HertzCylinder[float64]{}, err
	}
	return HertzCylinder[float64]{o[0], o[1]}, nil
}

// HertzCylinderContactPropagate is the form with correlated inputs. Inputs: force, e1, nu1, d1, e2, nu2, d2, length.
func HertzCylinderContactPropagate(values, stdDevs []float64, corr [][]float64) (HertzCylinder[Propagated], error) {
	p, err := propagateAll(cylinderEvals, values, stdDevs, corr)
	if err != nil {
		return HertzCylinder[Propagated]{}, err
	}
	return HertzCylinder[Propagated]{p[0], p[1]}, nil
}

// HertzCylinderContactU is the form with standard deviations (inputs independent). A nil diameter is a flat body.
func HertzCylinderContactU(force, e1, nu1 Measured, d1 *Measured, e2, nu2 Measured, d2 *Measured, length Measured) (HertzCylinder[Uncertain], error) {
	d1v, d1s := diam(d1)
	d2v, d2s := diam(d2)
	p, err := propagateAll(cylinderEvals,
		[]float64{force.Value, e1.Value, nu1.Value, d1v, e2.Value, nu2.Value, d2v, length.Value},
		[]float64{force.StdDev, e1.StdDev, nu1.StdDev, d1s, e2.StdDev, nu2.StdDev, d2s, length.StdDev}, nil)
	if err != nil {
		return HertzCylinder[Uncertain]{}, err
	}
	return HertzCylinder[Uncertain]{p[0].Output, p[1].Output}, nil
}
