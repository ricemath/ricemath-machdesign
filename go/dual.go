package machdesign

import "math"

// dual is a value with its exact partial derivatives (forward mode).
type dual struct {
	v float64
	g []float64
}

// eval is the result of an evaluation with its gradient.
type eval struct {
	value float64
	grad  []float64
}

func konst(n int, v float64) dual { return dual{v, make([]float64, n)} }

func vars(values []float64) []dual {
	out := make([]dual, len(values))
	for i, v := range values {
		out[i] = konst(len(values), v)
		out[i].g[i] = 1
	}
	return out
}

func (a dual) map2(b dual, v float64, da, db float64) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = da*a.g[i] + db*b.g[i]
	}
	return dual{v, g}
}

func (a dual) add(b dual) dual  { return a.map2(b, a.v+b.v, 1, 1) }
func (a dual) sub(b dual) dual  { return a.map2(b, a.v-b.v, 1, -1) }
func (a dual) mul(b dual) dual  { return a.map2(b, a.v*b.v, b.v, a.v) }
func (a dual) div(b dual) dual  { return a.map2(b, a.v/b.v, 1/b.v, -a.v/(b.v*b.v)) }
func (a dual) k(c float64) dual { return konst(len(a.g), c) }
func (a dual) sqrt() dual {
	r := math.Sqrt(a.v)
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = 0.5 / r * a.g[i]
	}
	return dual{r, g}
}
func (a dual) eval() eval { return eval{a.v, a.g} }

func checkFinite(values []float64, names []string) error {
	for i, n := range names {
		if math.IsNaN(values[i]) || math.IsInf(values[i], 0) {
			return &Error{Kind: KindNotFinite, Name: n}
		}
	}
	return nil
}

func allPositive(values []float64, names []string) error {
	if err := checkFinite(values, names); err != nil {
		return err
	}
	for i, n := range names {
		if values[i] <= 0 {
			return &Error{Kind: KindOutOfRange, Name: n}
		}
	}
	return nil
}

func (a dual) chain(v, d float64) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = d * a.g[i]
	}
	return dual{v, g}
}

func (a dual) inv() dual { return a.chain(1/a.v, -1/(a.v*a.v)) }

func (a dual) pow(p float64) dual { return a.chain(math.Pow(a.v, p), p*math.Pow(a.v, p-1)) }
