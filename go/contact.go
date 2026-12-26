package machdesign

import "math"

// Hertz contact of two elastic bodies (sphere and line contact). Units are SI:
// force in N, E in Pa, lengths in m, pressure in Pa. A diameter of nil means a
// flat surface. A negative diameter means a concave surface.

// HertzSphere is the result of a sphere contact.
type HertzSphere struct {
	// A is the radius of the contact circle in m.
	A float64
	// PMax is the peak pressure in Pa.
	PMax float64
	// Approach is the approach of the two bodies in m.
	Approach float64
}

// HertzCylinder is the result of a line contact.
type HertzCylinder struct {
	// B is the half width of the contact strip in m.
	B float64
	// PMax is the peak pressure in Pa.
	PMax float64
}

func flatDiameter(d *float64) float64 {
	if d == nil {
		return math.Inf(1)
	}
	return *d
}

func invDiameter(d float64, name string) (float64, error) {
	switch {
	case math.IsInf(d, 1):
		return 0, nil
	case d == 0 || math.IsInf(d, 0):
		return 0, outOfRange(name)
	}
	return 1 / d, nil
}

// contactPair gives the elastic term u and the curvature sum w of the pair.
func contactPair(force, e1, nu1, d1, e2, nu2, d2 float64) (u, w float64, err error) {
	if err = checkFinite([]float64{force, e1, nu1}, []string{"force", "e1", "nu1"}); err != nil {
		return
	}
	if math.IsNaN(d1) || math.IsNaN(d2) {
		return 0, 0, notFinite("d1")
	}
	if err = checkFinite([]float64{e2, nu2}, []string{"e2", "nu2"}); err != nil {
		return
	}
	if err = allPositive([]float64{force, e1, e2}, []string{"force", "e1", "e2"}); err != nil {
		return
	}
	if nu1 <= -1 || nu1 > 0.5 {
		return 0, 0, outOfRange("nu1")
	}
	if nu2 <= -1 || nu2 > 0.5 {
		return 0, 0, outOfRange("nu2")
	}
	u = (1-nu1*nu1)/e1 + (1-nu2*nu2)/e2
	i1, err := invDiameter(d1, "d1")
	if err != nil {
		return 0, 0, err
	}
	i2, err := invDiameter(d2, "d2")
	if err != nil {
		return 0, 0, err
	}
	w = i1 + i2
	if w <= 0 {
		return 0, 0, outOfRange("d1")
	}
	return u, w, nil
}

// HertzSphereContact gives the contact circle, the peak pressure and the
// approach of two spheres (or a sphere and a plane).
func HertzSphereContact(force, e1, nu1 float64, d1 *float64, e2, nu2 float64, d2 *float64) (HertzSphere, error) {
	u, w, err := contactPair(force, e1, nu1, flatDiameter(d1), e2, nu2, flatDiameter(d2))
	if err != nil {
		return HertzSphere{}, err
	}
	a := math.Pow(3*force*u/(8*w), 1.0/3.0)
	return HertzSphere{
		A:        a,
		PMax:     3 * force / (2 * math.Pi * a * a),
		Approach: 2 * a * a * w,
	}, nil
}

// HertzCylinderContact gives the half width of the contact strip and the peak
// pressure of two parallel cylinders of the contact length (above 0, in m).
func HertzCylinderContact(force, e1, nu1 float64, d1 *float64, e2, nu2 float64, d2 *float64, length float64) (HertzCylinder, error) {
	if err := allPositive([]float64{length}, []string{"length"}); err != nil {
		return HertzCylinder{}, err
	}
	u, w, err := contactPair(force, e1, nu1, flatDiameter(d1), e2, nu2, flatDiameter(d2))
	if err != nil {
		return HertzCylinder{}, err
	}
	b := math.Sqrt(2 * force * u / (math.Pi * length * w))
	return HertzCylinder{B: b, PMax: 2 * force / (math.Pi * b * length)}, nil
}
