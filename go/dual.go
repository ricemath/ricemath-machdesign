package machdesign

import "math"

// dual is a value with its exact partial derivatives for each input.
type dual struct {
	v float64
	g []float64
}

func dconst(n int, v float64) dual { return dual{v: v, g: make([]float64, n)} }

func dvars(values []float64) []dual {
	out := make([]dual, len(values))
	for i, v := range values {
		d := dconst(len(values), v)
		d.g[i] = 1
		out[i] = d
	}
	return out
}

func (a dual) chain(value, slope float64) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = slope * a.g[i]
	}
	return dual{v: value, g: g}
}

func (a dual) k(v float64) dual { return dconst(len(a.g), v) }

func (a dual) add(b dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i] + b.g[i]
	}
	return dual{a.v + b.v, g}
}

func (a dual) mul(b dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i]*b.v + a.v*b.g[i]
	}
	return dual{a.v * b.v, g}
}

func (a dual) div(b dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = (a.g[i]*b.v - a.v*b.g[i]) / (b.v * b.v)
	}
	return dual{a.v / b.v, g}
}

func (a dual) sqrt() dual {
	r := math.Sqrt(a.v)
	return a.chain(r, 0.5/r)
}

func (a dual) sub(b dual) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i] - b.g[i]
	}
	return dual{a.v - b.v, g}
}

func (a dual) inv() dual { return a.k(1).div(a) }

func (a dual) ln() dual { return a.chain(math.Log(a.v), 1/a.v) }

func (a dual) tan() dual {
	c := math.Cos(a.v)
	return a.chain(math.Tan(a.v), 1/(c*c))
}

// seam is a limit of a branch of a formula: the signed distance, its gradient and the input name.
type seam struct {
	dist float64
	grad []float64
	name string
}

// eval is the result of a formula: the value, its gradient and the branch limits.
type eval struct {
	value float64
	grad  []float64
	seams []seam
}

func (a dual) eval() eval { return eval{value: a.v, grad: a.g} }

func checkFinite(values []float64, names []string) error {
	for i, v := range values {
		if math.IsNaN(v) || math.IsInf(v, 0) {
			return notFinite(names[i])
		}
	}
	return nil
}

// allPositive checks that each value is finite and above 0.
func allPositive(values []float64, names []string) error {
	for i, v := range values {
		if math.IsNaN(v) || math.IsInf(v, 0) {
			return notFinite(names[i])
		}
		if v <= 0 {
			return outOfRange(names[i])
		}
	}
	return nil
}

func (a dual) pow(p float64) dual { return a.chain(math.Pow(a.v, p), p*math.Pow(a.v, p-1)) }

func (a dual) sin() dual { return a.chain(math.Sin(a.v), math.Cos(a.v)) }

func (a dual) cos() dual { return a.chain(math.Cos(a.v), -math.Sin(a.v)) }

// powd is a to the power e (both with derivatives); a is above 0.
func (a dual) powd(e dual) dual {
	value := math.Pow(a.v, e.v)
	dv := e.v * math.Pow(a.v, e.v-1)
	de := value * math.Log(a.v)
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = dv*a.g[i] + de*e.g[i]
	}
	return dual{value, g}
}

// expm1OverX is expm1(x)/x (1 at 0) with its exact derivative; stable near 0.
func (a dual) expm1OverX() dual {
	x := a.v
	if x == 0 {
		return a.chain(1, 1.0/2.0)
	}
	g := math.Expm1(x) / x
	var dg float64
	if math.Abs(x) < 0.05 {
		c := [7]float64{1.0 / 2.0, 1.0 / 3.0, 1.0 / 8.0, 1.0 / 30.0, 1.0 / 144.0, 1.0 / 840.0, 1.0 / 5760.0}
		for i := len(c) - 1; i >= 0; i-- {
			dg = dg*x + c[i]
		}
	} else {
		dg = (math.Exp(x)*(x-1) + 1) / (x * x)
	}
	return a.chain(g, dg)
}
