package machdesign

import "math"

// Fatigue: endurance limit, finite life and fatigue safety factors. Units are SI:
// stresses in Pa, diameters in m, cycles are counts. This file is a port of src/fatigue.rs.

const (
	mmPerM      = 1000.0
	cyclesLow   = 1.0e3
	cyclesHigh  = 1.0e6
	mpa         = 1.0e6
	fLow        = 0.5
	marinMax    = 1.5
	basquinDiv  = 3.0
	marinFactor = 6
)

// SizeFactorSet is a calibration set of the size factor (spec/settings.tsv key size_factor).
type SizeFactorSet struct {
	ReferenceDiameter Measured
	Exponent          Measured
	Boundary          Measured
	LargeCoefficient  Measured
	LargeExponent     Measured
	ValidMaxDiameter  float64
	Key               string
}

// SizeFactorNASARP1123 is the set nasa_rp1123 (NASA RP-1123, equations 21 and 22).
var SizeFactorNASARP1123 = SizeFactorSet{
	ReferenceDiameter: Exact(0.0076),
	Exponent:          Exact(-17.0 / 250.0),
	Boundary:          Exact(0.05),
	LargeCoefficient:  Exact(1.85),
	LargeExponent:     Exact(-19.0 / 100.0),
	ValidMaxDiameter:  0.25,
	Key:               "nasa_rp1123",
}

// SizeFactorByKey gives the set with the key, and false when no set has it.
func SizeFactorByKey(key string) (SizeFactorSet, bool) {
	if key == "nasa_rp1123" {
		return SizeFactorNASARP1123, true
	}
	return SizeFactorSet{}, false
}

// EnduranceLimitSet is a calibration set of the endurance limit estimate (key endurance_limit).
type EnduranceLimitSet struct {
	Ratio    Measured
	SutLimit Measured
	Cap      Measured
	Key      string
}

// EnduranceLimitNASARP1123 is the set nasa_rp1123_endurance (NASA RP-1123, equation 20).
var EnduranceLimitNASARP1123 = EnduranceLimitSet{
	Ratio:    Exact(0.5),
	SutLimit: Exact(1.4e9),
	Cap:      Exact(7.0e8),
	Key:      "nasa_rp1123_endurance",
}

// EnduranceLimitByKey gives the set with the key, and false when no set has it.
func EnduranceLimitByKey(key string) (EnduranceLimitSet, bool) {
	if key == "nasa_rp1123_endurance" {
		return EnduranceLimitNASARP1123, true
	}
	return EnduranceLimitSet{}, false
}

// rangeCheck is a range of an input: outside it (with 2 standard deviations) the result has a warning.
type rangeCheck struct {
	index    int
	lo, hi   float64
	argument string
}

// finishS adds the variance of the settings (partial times standard deviation) and the warnings of ranges.
func finishS(ev eval, values, stdDevs []float64, correlation [][]float64, settings [][2]float64, ranges []rangeCheck) (Propagated, error) {
	p, err := finish(ev, stdDevs, correlation)
	if err != nil {
		return Propagated{}, err
	}
	extra := 0.0
	for _, s := range settings {
		extra += (s[0] * s[1]) * (s[0] * s[1])
	}
	p.Output.StdDev = math.Sqrt(p.Output.StdDev*p.Output.StdDev + extra)
	if p.Output.Warning == nil {
		for _, r := range ranges {
			if values[r.index]-2*stdDevs[r.index] < r.lo || values[r.index]+2*stdDevs[r.index] > r.hi {
				p.Output.Warning = &Warning{Kind: WarningNearLimit, Input: r.argument}
				break
			}
		}
	}
	return p, nil
}

// ------------------------------------------------------ endurance estimate

func enduranceEval(set EnduranceLimitSet, v []float64) (eval, [][2]float64, error) {
	sut := v[0]
	if err := positive(sut, "sut"); err != nil {
		return eval{}, nil, err
	}
	var value float64
	var grad []float64
	var partials [3]float64
	if sut <= set.SutLimit.value {
		value, grad, partials = set.Ratio.value*sut, []float64{set.Ratio.value}, [3]float64{sut, 0, 0}
	} else {
		value, grad, partials = set.Cap.value, []float64{0}, [3]float64{0, 0, 1}
	}
	ev := eval{value: value, grad: grad, seams: []seam{{set.SutLimit.value - sut, []float64{-1}, "sut"}}}
	s := [][2]float64{
		{partials[0], set.Ratio.stdDev},
		{partials[1], set.SutLimit.stdDev},
		{partials[2], set.Cap.stdDev},
	}
	return ev, s, nil
}

func enduranceSet(settings Settings) (EnduranceLimitSet, error) {
	bad := &Error{Kind: KindBadSetting, Argument: "endurance_limit"}
	if settings.Validate() != nil {
		return EnduranceLimitSet{}, bad
	}
	set, ok := EnduranceLimitByKey(settings.EnduranceLimit)
	if !ok {
		return EnduranceLimitSet{}, bad
	}
	set.Ratio, _ = settings.Get("endurance_limit.ratio")
	set.SutLimit, _ = settings.Get("endurance_limit.sut_limit")
	set.Cap, _ = settings.Get("endurance_limit.cap")
	return set, nil
}

// EnduranceLimitEstimate gives the endurance limit Se' of a steel specimen from its tensile strength
// sut (Pa, above 0): 0.5 sut up to 1400 MPa, else 700 MPa (NASA RP-1123, equation 20). Result in Pa.
func EnduranceLimitEstimate(sut float64) (float64, error) {
	return EnduranceLimitEstimateWith(DefaultSettings(), sut)
}

// EnduranceLimitEstimateWith is the form with the settings of the caller (settings.EnduranceLimit).
func EnduranceLimitEstimateWith(settings Settings, sut float64) (float64, error) {
	set, err := enduranceSet(settings)
	if err != nil {
		return 0, err
	}
	ev, _, err := enduranceEval(set, []float64{sut})
	return nanFree(ev.value, err)
}

// EnduranceLimitEstimatePropagate is the form with correlated inputs (sut) and the gradient.
// The standard deviations of the settings of the set are included.
func EnduranceLimitEstimatePropagate(settings Settings, values, stdDevs [1]float64, correlation [][]float64) (Propagated, error) {
	set, err := enduranceSet(settings)
	if err != nil {
		return Propagated{}, err
	}
	ev, s, err := enduranceEval(set, values[:])
	if err != nil {
		return Propagated{}, err
	}
	return finishS(ev, values[:], stdDevs[:], correlation, s, nil)
}

// EnduranceLimitEstimateU is the form with a standard deviation.
func EnduranceLimitEstimateU(settings Settings, sut Measured) (Uncertain, error) {
	p, err := EnduranceLimitEstimatePropagate(settings, [1]float64{sut.value}, [1]float64{sut.stdDev}, nil)
	return p.Output, err
}

// ------------------------------------------------------------ size factor

func sizeEval(set SizeFactorSet, v []float64) (eval, [][2]float64, error) {
	d := v[0]
	if err := positive(d, "diameter"); err != nil {
		return eval{}, nil, err
	}
	if d > set.ValidMaxDiameter {
		return eval{}, nil, outOfRange("diameter")
	}
	boundary := set.Boundary.value
	var value, exponent float64
	var partials [4]float64
	if d <= boundary {
		d0, e := set.ReferenceDiameter.value, set.Exponent.value
		kb := math.Pow(d/d0, e)
		value, exponent = kb, e
		partials = [4]float64{-e * kb / d0, kb * math.Log(d/d0), 0, 0}
	} else {
		c, e := set.LargeCoefficient.value, set.LargeExponent.value
		kb := c * math.Pow(mmPerM*d, e)
		value, exponent = kb, e
		partials = [4]float64{0, 0, kb / c, kb * math.Log(mmPerM*d)}
	}
	ev := eval{value: value, grad: []float64{exponent * value / d},
		seams: []seam{{boundary - d, []float64{-1}, "diameter"}}}
	s := [][2]float64{
		{partials[0], set.ReferenceDiameter.stdDev},
		{partials[1], set.Exponent.stdDev},
		{partials[2], set.LargeCoefficient.stdDev},
		{partials[3], set.LargeExponent.stdDev},
	}
	return ev, s, nil
}

// SizeFactor gives the size factor kb of a shaft in bending (NASA RP-1123, equations 21 and 22) for
// the set (SizeFactorNASARP1123 is the default). diameter in m, above 0 and at most 0.25. The result is a number.
func SizeFactor(set SizeFactorSet, diameter float64) (float64, error) {
	ev, _, err := sizeEval(set, []float64{diameter})
	return nanFree(ev.value, err)
}

// SizeFactorPropagate is the form with correlated inputs (diameter) and the gradient.
func SizeFactorPropagate(set SizeFactorSet, values, stdDevs [1]float64, correlation [][]float64) (Propagated, error) {
	ev, s, err := sizeEval(set, values[:])
	if err != nil {
		return Propagated{}, err
	}
	return finishS(ev, values[:], stdDevs[:], correlation, s,
		[]rangeCheck{{0, 0, set.ValidMaxDiameter, "diameter"}})
}

// SizeFactorU is the form with a standard deviation.
func SizeFactorU(set SizeFactorSet, diameter Measured) (Uncertain, error) {
	p, err := SizeFactorPropagate(set, [1]float64{diameter.value}, [1]float64{diameter.stdDev}, nil)
	return p.Output, err
}

// ---------------------------------------------------------- surface factor

func surfaceEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"sut", "a", "b"}); err != nil {
		return eval{}, err
	}
	if err := positive(v[0], "sut"); err != nil {
		return eval{}, err
	}
	if err := positive(v[1], "a"); err != nil {
		return eval{}, err
	}
	sut, a, b := v[0]/mpa, v[1], v[2]
	raw := a * math.Pow(sut, b)
	g := []float64{b * raw / v[0], raw / a, raw * math.Log(sut)}
	ev := eval{value: raw, grad: g}
	if raw >= 1 {
		ev = eval{value: 1, grad: []float64{0, 0, 0}}
	}
	ev.seams = []seam{{1 - raw, []float64{-g[0], -g[1], -g[2]}, "sut"}}
	return ev, nil
}

// SurfaceFactor gives ka = a (sut in MPa)^b, limited to 1. a and b have no default: the editions of the
// textbooks give different numbers. sut in Pa and above 0; a above 0; b is dimensionless.
func SurfaceFactor(sut, a, b float64) (float64, error) {
	ev, err := surfaceEval([]float64{sut, a, b})
	return nanFree(ev.value, err)
}

// SurfaceFactorPropagate is the form with correlated inputs (sut, a, b) and the gradient.
func SurfaceFactorPropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	ev, err := surfaceEval(values[:])
	return propagate(ev, err, stdDevs[:], correlation)
}

// SurfaceFactorU is the form with standard deviations (inputs independent).
func SurfaceFactorU(sut, a, b Measured) (Uncertain, error) {
	return uForm(surfaceEval, sut, a, b)
}

// ---------------------------------------------------------- Marin product

// MarinNames are the names of the six Marin factors, in the order of MarinFactors.
var MarinNames = [marinFactor]string{"surface", "size", "load", "temperature", "reliability", "miscellaneous"}

// MarinFactors holds the Marin factors. A factor that is nil is not used (it counts as 1).
type MarinFactors struct {
	Surface, Size, Load, Temperature, Reliability, Miscellaneous *float64
}

func (f MarinFactors) array() [marinFactor]*float64 {
	return [marinFactor]*float64{f.Surface, f.Size, f.Load, f.Temperature, f.Reliability, f.Miscellaneous}
}

// Marin is the result of MarinEnduranceLimit: the limit (Pa) and the factors that were used.
type Marin struct {
	Value float64
	Used  [marinFactor]bool
}

func marinEval(v []float64, used [marinFactor]bool) (eval, error) {
	names := []string{"se_prime"}
	names = append(names, MarinNames[:]...)
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := positive(v[0], "se_prime"); err != nil {
		return eval{}, err
	}
	for i := 0; i < marinFactor; i++ {
		if used[i] && !(v[i+1] > 0 && v[i+1] <= marinMax) {
			return eval{}, outOfRange(MarinNames[i])
		}
	}
	f := func(i int) float64 {
		if used[i] {
			return v[i+1]
		}
		return 1
	}
	value := v[0]
	for i := 0; i < marinFactor; i++ {
		value *= f(i)
	}
	grad := make([]float64, 7)
	grad[0] = value / v[0]
	for i := 0; i < marinFactor; i++ {
		p := v[0]
		for j := 0; j < marinFactor; j++ {
			if j != i {
				p *= f(j)
			}
		}
		grad[i+1] = p
	}
	return eval{value: value, grad: grad}, nil
}

// MarinEnduranceLimit gives the corrected endurance limit se_prime (Pa, above 0) times the factors that
// are set (each above 0 and at most 1.5), and tells which factors were used.
func MarinEnduranceLimit(sePrime float64, factors MarinFactors) (Marin, error) {
	v := []float64{sePrime, 1, 1, 1, 1, 1, 1}
	var used [marinFactor]bool
	for i, p := range factors.array() {
		if p != nil {
			v[i+1] = *p
			used[i] = true
		}
	}
	ev, err := marinEval(v, used)
	return Marin{Value: ev.value, Used: used}, err
}

// MarinEnduranceLimitPropagate is the form with correlated inputs (se_prime and the six factors) and the
// gradient. used[i] tells that the factor MarinNames[i] is in the product.
func MarinEnduranceLimitPropagate(values, stdDevs [7]float64, correlation [][]float64, used [6]bool) (Propagated, error) {
	ev, err := marinEval(values[:], used)
	if err != nil {
		return Propagated{}, err
	}
	u := stdDevs
	var checked []rangeCheck
	for i := 0; i < marinFactor; i++ {
		if !used[i] {
			u[i+1] = 0
		} else {
			checked = append(checked, rangeCheck{i + 1, 0, marinMax, MarinNames[i]})
		}
	}
	return finishS(ev, values[:], u[:], correlation, nil, checked)
}

// MarinEnduranceLimitU is the form with standard deviations (inputs independent). A nil factor is not used.
func MarinEnduranceLimitU(sePrime Measured, factors [6]*Measured) (Uncertain, error) {
	v := [7]float64{sePrime.value, 1, 1, 1, 1, 1, 1}
	u := [7]float64{sePrime.stdDev}
	var used [marinFactor]bool
	for i, m := range factors {
		if m != nil {
			v[i+1], u[i+1], used[i] = m.value, m.stdDev, true
		}
	}
	p, err := MarinEnduranceLimitPropagate(v, u, nil, used)
	return p.Output, err
}

// ------------------------------------------------------------ Basquin line

// Life is a result of BasquinCycles: a number of cycles, or no failure expected.
type Life struct {
	Cycles            float64
	NoFailureExpected bool
}

func basquinCheck(sut, se, f float64) error {
	if err := positive(sut, "sut"); err != nil {
		return err
	}
	if err := positive(se, "se"); err != nil {
		return err
	}
	if math.IsNaN(f) || math.IsInf(f, 0) {
		return notFinite("f")
	}
	if !(f >= fLow && f <= 1) {
		return outOfRange("f")
	}
	if f*sut <= se {
		return outOfRange("se")
	}
	return nil
}

// basquinAB gives a and b of the line S = a N^b and the derivatives of ln a and of b.
func basquinAB(sut, se, f float64) (a, b float64, da, db [3]float64) {
	a = f * sut * f * sut / se
	b = -math.Log10(f*sut/se) / basquinDiv
	da = [3]float64{2 / sut, -1 / se, 2 / f}
	k := 1 / (basquinDiv * math.Ln10)
	db = [3]float64{-k / sut, k / se, -k / f}
	return a, b, da, db
}

func strengthEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"cycles", "sut", "se", "f"}); err != nil {
		return eval{}, err
	}
	if err := positive(v[0], "cycles"); err != nil {
		return eval{}, err
	}
	if err := basquinCheck(v[1], v[2], v[3]); err != nil {
		return eval{}, err
	}
	if !(v[0] >= cyclesLow && v[0] <= cyclesHigh) {
		return eval{}, outOfRange("cycles")
	}
	a, b, da, db := basquinAB(v[1], v[2], v[3])
	lnN := math.Log(v[0])
	s := a * math.Pow(v[0], b)
	g := []float64{
		b * s / v[0],
		s * (da[0] + db[0]*lnN),
		s * (da[1] + db[1]*lnN),
		s * (da[2] + db[2]*lnN),
	}
	return eval{value: s, grad: g}, nil
}

// BasquinStrength gives the strength at a number of cycles (1e3 to 1e6) on the Basquin line through
// f sut at 1e3 cycles and se at 1e6 cycles. sut and se in Pa; f from 0.5 to 1.
func BasquinStrength(cycles, sut, se, f float64) (float64, error) {
	ev, err := strengthEval([]float64{cycles, sut, se, f})
	return nanFree(ev.value, err)
}

// BasquinStrengthPropagate is the form with correlated inputs (cycles, sut, se, f) and the gradient.
func BasquinStrengthPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	ev, err := strengthEval(values[:])
	if err != nil {
		return Propagated{}, err
	}
	return finishS(ev, values[:], stdDevs[:], correlation, nil,
		[]rangeCheck{{0, cyclesLow, cyclesHigh, "cycles"}, {3, fLow, 1, "f"}})
}

// BasquinStrengthU is the form with standard deviations (inputs independent).
func BasquinStrengthU(cycles, sut, se, f Measured) (Uncertain, error) {
	p, err := BasquinStrengthPropagate(
		[4]float64{cycles.value, sut.value, se.value, f.value},
		[4]float64{cycles.stdDev, sut.stdDev, se.stdDev, f.stdDev}, nil)
	return p.Output, err
}

// cyclesEval gives the cycles to failure; ok is false when no failure is expected (sa below se).
func cyclesEval(v []float64) (ev eval, ok bool, err error) {
	if err = checkFinite(v, []string{"sa", "sut", "se", "f"}); err != nil {
		return eval{}, false, err
	}
	if err = positive(v[0], "sa"); err != nil {
		return eval{}, false, err
	}
	if err = basquinCheck(v[1], v[2], v[3]); err != nil {
		return eval{}, false, err
	}
	if v[0] < v[2] {
		return eval{}, false, nil
	}
	if v[0] > v[3]*v[1] {
		return eval{}, false, outOfRange("sa")
	}
	a, b, da, db := basquinAB(v[1], v[2], v[3])
	g0 := math.Log(v[0] / a)
	n := math.Exp(g0 / b)
	part := func(dlnSa, dla, dbi float64) float64 {
		return n * ((dlnSa-dla)/b - g0*dbi/(b*b))
	}
	g := []float64{
		part(1/v[0], 0, 0),
		part(0, da[0], db[0]),
		part(0, da[1], db[1]),
		part(0, da[2], db[2]),
	}
	return eval{value: n, grad: g}, true, nil
}

// BasquinCycles gives the cycles to failure for a reversed alternating stress sa_reversed on the Basquin
// line. A stress below se gives NoFailureExpected. A stress above f sut is an error.
func BasquinCycles(saReversed, sut, se, f float64) (Life, error) {
	ev, ok, err := cyclesEval([]float64{saReversed, sut, se, f})
	if err != nil {
		return Life{}, err
	}
	if !ok {
		return Life{NoFailureExpected: true}, nil
	}
	return Life{Cycles: ev.value}, nil
}

// BasquinCyclesPropagate is the form with correlated inputs (sa_reversed, sut, se, f) and the gradient.
// No failure expected gives an error of kind Unavailable.
func BasquinCyclesPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	ev, ok, err := cyclesEval(values[:])
	if err != nil {
		return Propagated{}, err
	}
	if !ok {
		return Propagated{}, &Error{Kind: KindUnavailable, Reason: "no failure expected"}
	}
	return finishS(ev, values[:], stdDevs[:], correlation, nil, []rangeCheck{{3, fLow, 1, "f"}})
}

// BasquinCyclesU is the form with standard deviations (inputs independent).
func BasquinCyclesU(saReversed, sut, se, f Measured) (Uncertain, error) {
	p, err := BasquinCyclesPropagate(
		[4]float64{saReversed.value, sut.value, se.value, f.value},
		[4]float64{saReversed.stdDev, sut.stdDev, se.stdDev, f.stdDev}, nil)
	return p.Output, err
}

// ----------------------------------------------------------- safety factors

type fatigueLine int

const (
	lineGoodman fatigueLine = iota
	lineSoderberg
	lineGerber
	lineElliptic
)

func lineEval(line fatigueLine, v []float64) (eval, error) {
	if err := checkFinite(v, []string{"sa", "sm", "se", "strength"}); err != nil {
		return eval{}, err
	}
	if v[0] < 0 {
		return eval{}, outOfRange("sa")
	}
	if err := positive(v[2], "se"); err != nil {
		return eval{}, err
	}
	if err := positive(v[3], "strength"); err != nil {
		return eval{}, err
	}
	sm := math.Max(v[1], 0)
	a, b := v[0]/v[2], sm/v[3]
	var d, dda, ddb float64
	switch line {
	case lineGoodman, lineSoderberg:
		d, dda, ddb = a+b, 1, 1
	case lineGerber:
		s := math.Sqrt(a*a + 4*b*b)
		if s != 0 {
			d, dda, ddb = (a+s)/2, (1+a/s)/2, 2*b/s
		}
	case lineElliptic:
		r := math.Sqrt(a*a + b*b)
		if r != 0 {
			d, dda, ddb = r, a/r, b/r
		}
	}
	if d <= 0 {
		nan := math.NaN()
		return eval{value: math.Inf(1), grad: []float64{nan, nan, nan, nan}}, nil
	}
	n := 1 / d
	n2 := n * n
	meanActive := 0.0
	if v[1] > 0 {
		meanActive = 1
	}
	g := []float64{
		-n2 * dda / v[2],
		-n2 * ddb / v[3] * meanActive,
		n2 * dda * v[0] / (v[2] * v[2]),
		n2 * ddb * sm / (v[3] * v[3]),
	}
	return eval{value: n, grad: g, seams: []seam{{v[1], []float64{0, 1, 0, 0}, "sm"}}}, nil
}

func langerEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"sa", "sm", "sy"}); err != nil {
		return eval{}, err
	}
	if v[0] < 0 {
		return eval{}, outOfRange("sa")
	}
	if err := positive(v[2], "sy"); err != nil {
		return eval{}, err
	}
	t := v[0] + math.Abs(v[1])
	if t <= 0 {
		nan := math.NaN()
		return eval{value: math.Inf(1), grad: []float64{nan, nan, nan}}, nil
	}
	n := v[2] / t
	sign := 1.0
	if v[1] < 0 {
		sign = -1
	}
	return eval{value: n, grad: []float64{-n / t, -n / t * sign, 1 / t},
		seams: []seam{{v[1], []float64{0, 1, 0}, "sm"}}}, nil
}

func fatGoodmanEval(v []float64) (eval, error)  { return lineEval(lineGoodman, v) }
func soderbergEval(v []float64) (eval, error)   { return lineEval(lineSoderberg, v) }
func gerberEval(v []float64) (eval, error)      { return lineEval(lineGerber, v) }
func fatEllipticEval(v []float64) (eval, error) { return lineEval(lineElliptic, v) }

// ModifiedGoodman gives the safety factor of the modified Goodman line: alternating stress sa (Pa, not
// below 0), mean stress sm (below 0 counts as 0), endurance limit se and tensile strength sut (Pa, above 0).
func ModifiedGoodman(sa, sm, se, sut float64) (SafetyFactor, error) {
	e, err := fatGoodmanEval([]float64{sa, sm, se, sut})
	return intoFactor(e.value), err
}

// ModifiedGoodmanPropagate is the form with correlated inputs (sa, sm, se, sut) and the gradient.
func ModifiedGoodmanPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := fatGoodmanEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ModifiedGoodmanU is the form with standard deviations (inputs independent).
func ModifiedGoodmanU(sa, sm, se, sut Measured) (Uncertain, error) {
	return uForm(fatGoodmanEval, sa, sm, se, sut)
}

// Soderberg gives the safety factor of the Soderberg line (sa, sm, se, sy in Pa).
func Soderberg(sa, sm, se, sy float64) (SafetyFactor, error) {
	e, err := soderbergEval([]float64{sa, sm, se, sy})
	return intoFactor(e.value), err
}

// SoderbergPropagate is the form with correlated inputs (sa, sm, se, sy) and the gradient.
func SoderbergPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := soderbergEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// SoderbergU is the form with standard deviations (inputs independent).
func SoderbergU(sa, sm, se, sy Measured) (Uncertain, error) {
	return uForm(soderbergEval, sa, sm, se, sy)
}

// Gerber gives the safety factor of the Gerber parabola (sa, sm, se, sut in Pa).
func Gerber(sa, sm, se, sut float64) (SafetyFactor, error) {
	e, err := gerberEval([]float64{sa, sm, se, sut})
	return intoFactor(e.value), err
}

// GerberPropagate is the form with correlated inputs (sa, sm, se, sut) and the gradient.
func GerberPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := gerberEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// GerberU is the form with standard deviations (inputs independent).
func GerberU(sa, sm, se, sut Measured) (Uncertain, error) {
	return uForm(gerberEval, sa, sm, se, sut)
}

// Elliptic gives the safety factor of the ASME elliptic line (sa, sm, se, sy in Pa).
func Elliptic(sa, sm, se, sy float64) (SafetyFactor, error) {
	e, err := fatEllipticEval([]float64{sa, sm, se, sy})
	return intoFactor(e.value), err
}

// EllipticPropagate is the form with correlated inputs (sa, sm, se, sy) and the gradient.
func EllipticPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := fatEllipticEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// EllipticU is the form with standard deviations (inputs independent).
func EllipticU(sa, sm, se, sy Measured) (Uncertain, error) {
	return uForm(fatEllipticEval, sa, sm, se, sy)
}

// LangerFirstCycle gives the safety factor against yield in the first cycle: sy / (sa + |sm|) (Pa).
func LangerFirstCycle(sa, sm, sy float64) (SafetyFactor, error) {
	e, err := langerEval([]float64{sa, sm, sy})
	return intoFactor(e.value), err
}

// LangerFirstCyclePropagate is the form with correlated inputs (sa, sm, sy) and the gradient.
func LangerFirstCyclePropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	e, err := langerEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// LangerFirstCycleU is the form with standard deviations (inputs independent).
func LangerFirstCycleU(sa, sm, sy Measured) (Uncertain, error) {
	return uForm(langerEval, sa, sm, sy)
}

// ------------------------------------------------------------ Miner damage

func minerCheck(applied, toFailure []float64) error {
	if len(applied) != len(toFailure) {
		return outOfRange("to_failure")
	}
	for i, n := range applied {
		if math.IsNaN(n) || math.IsInf(n, 0) {
			return notFinite("applied")
		}
		if n < 0 {
			return outOfRange("applied")
		}
		if err := positive(toFailure[i], "to_failure"); err != nil {
			return err
		}
	}
	return nil
}

// PalmgrenMinerDamage gives the sum of applied[i] / toFailure[i]: the damage by the Palmgren-Miner rule
// (failure at 1). The lists have the same length; applied is not below 0 and toFailure is above 0.
func PalmgrenMinerDamage(applied, toFailure []float64) (float64, error) {
	if err := minerCheck(applied, toFailure); err != nil {
		return 0, err
	}
	d := 0.0
	for i, n := range applied {
		d += n / toFailure[i]
	}
	return d, nil
}

// PalmgrenMinerDamageU is the form with standard deviations (inputs independent).
func PalmgrenMinerDamageU(applied, toFailure []Measured) (Uncertain, error) {
	if len(applied) != len(toFailure) {
		return Uncertain{}, outOfRange("to_failure")
	}
	d, sum := 0.0, 0.0
	for i, n := range applied {
		big := toFailure[i]
		if err := minerCheck([]float64{n.value}, []float64{big.value}); err != nil {
			return Uncertain{}, err
		}
		d += n.value / big.value
		g1, g2 := 1/big.value, -n.value/(big.value*big.value)
		sum += (g1*n.stdDev)*(g1*n.stdDev) + (g2*big.stdDev)*(g2*big.stdDev)
	}
	return Uncertain{Value: d, StdDev: math.Sqrt(sum)}, nil
}
