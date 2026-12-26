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
