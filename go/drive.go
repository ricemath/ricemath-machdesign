package machdesign

import "math"

// Shafts, spur gears and rolling bearings: shaft diameter and safety factor,
// tooth stresses and bearing life. Units are SI: moments in N m, stresses in
// Pa, lengths in m, loads in N, angles in rad, speed in 1/s. The load factors
// of a gear, the form factor Y and the bearing factors X and Y are arguments.

// BearingKind is the type of a rolling bearing, for the load-life exponent of the settings.
type BearingKind int

const (
	// BearingBall is a ball bearing (setting bearing_exponent_ball).
	BearingBall BearingKind = iota
	// BearingRoller is a roller bearing (setting bearing_exponent_roller).
	BearingRoller
)

// root is sqrt(sum of c_i x_i^2). At 0 the value is 0 and the derivative is given as 0.
func root(c []float64, x []dual) dual {
	r := x[0].k(0)
	for i := range c {
		r = r.add(x[i].k(c[i]).mul(x[i]).mul(x[i]))
	}
	if r.v == 0 {
		return x[0].k(0)
	}
	return r.sqrt()
}

// checkShaft: the inputs are finite; those from first on are above 0, and so is input 0 when diameter is set.
func checkShaft(v []float64, names []string, first int, diameter bool) error {
	if err := checkFinite(v, names); err != nil {
		return err
	}
	if diameter {
		if err := allPositive(v[:1], names[:1]); err != nil {
			return err
		}
	}
	return allPositive(v[first:], names[first:])
}

var (
	goodmanNames        = []string{"ma", "mm", "ta", "tm", "se", "sut", "kf", "kfs", "n"}
	ellipticNames       = []string{"ma", "mm", "ta", "tm", "se", "sy", "kf", "kfs", "n"}
	safetyGoodmanNames  = []string{"d", "ma", "mm", "ta", "tm", "se", "sut", "kf", "kfs"}
	safetyEllipticNames = []string{"d", "ma", "mm", "ta", "tm", "se", "sy", "kf", "kfs"}
)

// goodmanSum is sqrt(4 (Kf Ma)^2 + 3 (Kfs Ta)^2)/Se + sqrt(.. Mm, Tm ..)/Sut.
func goodmanSum(x []dual, i [9]int) dual {
	ma, mm, ta, tm, se, sut, kf, kfs := x[i[0]], x[i[1]], x[i[2]], x[i[3]], x[i[4]], x[i[5]], x[i[6]], x[i[7]]
	a := root([]float64{4, 3}, []dual{kf.mul(ma), kfs.mul(ta)}).div(se)
	b := root([]float64{4, 3}, []dual{kf.mul(mm), kfs.mul(tm)}).div(sut)
	return a.add(b)
}

func ellipticSum(x []dual, i [9]int) dual {
	ma, mm, ta, tm, se, sy, kf, kfs := x[i[0]], x[i[1]], x[i[2]], x[i[3]], x[i[4]], x[i[5]], x[i[6]], x[i[7]]
	return root([]float64{4, 3, 4, 3}, []dual{
		kf.mul(ma).div(se), kfs.mul(ta).div(se), kf.mul(mm).div(sy), kfs.mul(tm).div(sy),
	})
}

func shaftDiameter(d3 dual) (eval, error) {
	if d3.v <= 0 {
		return eval{}, outOfRange("loads")
	}
	return d3.pow(1.0 / 3.0).eval(), nil
}

func goodmanEval(v []float64) (eval, error) {
	if err := checkShaft(v, goodmanNames, 4, false); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	s := goodmanSum(x, [9]int{0, 1, 2, 3, 4, 5, 6, 7, 8})
	return shaftDiameter(x[8].k(16).mul(x[8]).div(x[8].k(math.Pi)).mul(s))
}

func ellipticEval(v []float64) (eval, error) {
	if err := checkShaft(v, ellipticNames, 4, false); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	s := ellipticSum(x, [9]int{0, 1, 2, 3, 4, 5, 6, 7, 8})
	return shaftDiameter(x[8].k(16).mul(x[8]).div(x[8].k(math.Pi)).mul(s))
}

func shaftSafety(d, s dual) (eval, error) {
	if s.v <= 0 {
		return eval{}, outOfRange("loads")
	}
	return d.mul(d).mul(d).mul(d.k(math.Pi)).div(d.k(16)).div(s).eval(), nil
}

func safetyGoodmanEval(v []float64) (eval, error) {
	if err := checkShaft(v, safetyGoodmanNames, 5, true); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return shaftSafety(x[0], goodmanSum(x, [9]int{1, 2, 3, 4, 5, 6, 7, 8, 0}))
}

func safetyEllipticEval(v []float64) (eval, error) {
	if err := checkShaft(v, safetyEllipticNames, 5, true); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return shaftSafety(x[0], ellipticSum(x, [9]int{1, 2, 3, 4, 5, 6, 7, 8, 0}))
}

// plain gives the value of an evaluation.
func plain(e eval, err error) (float64, error) {
	if err != nil {
		return 0, err
	}
	return nanFree(e.value, nil)
}

// nanFree turns a NaN result (for example from an overflow) into the error NotFinite.
func nanFree(v float64, err error) (float64, error) {
	if err == nil && math.IsNaN(v) {
		return 0, notFinite("result")
	}
	return v, err
}

// ShaftDiameterDeGoodman gives the diameter d (m) of a solid round shaft
// (distortion energy, Goodman line): d^3 = (16 n/pi) (sqrt(4 (Kf Ma)^2 + 3 (Kfs Ta)^2)/Se
// + sqrt(4 (Kf Mm)^2 + 3 (Kfs Tm)^2)/Sut). ma, mm, ta, tm are moments in N m;
// se and sut are in Pa; kf, kfs and n are above 0.
func ShaftDiameterDeGoodman(ma, mm, ta, tm, se, sut, kf, kfs, n float64) (float64, error) {
	return plain(goodmanEval([]float64{ma, mm, ta, tm, se, sut, kf, kfs, n}))
}

// ShaftDiameterDeGoodmanPropagate is the form with correlated inputs (nil means independent).
func ShaftDiameterDeGoodmanPropagate(values, stdDevs [9]float64, correlation [][]float64) (Propagated, error) {
	e, err := goodmanEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ShaftDiameterDeGoodmanU is the form with standard deviations (inputs independent).
func ShaftDiameterDeGoodmanU(ma, mm, ta, tm, se, sut, kf, kfs, n Measured) (Uncertain, error) {
	return uForm(goodmanEval, ma, mm, ta, tm, se, sut, kf, kfs, n)
}

// ShaftDiameterDeElliptic gives the diameter d (m) of a solid round shaft
// (distortion energy, elliptic line). Arguments as ShaftDiameterDeGoodman with
// sy (yield strength, Pa) in place of sut.
func ShaftDiameterDeElliptic(ma, mm, ta, tm, se, sy, kf, kfs, n float64) (float64, error) {
	return plain(ellipticEval([]float64{ma, mm, ta, tm, se, sy, kf, kfs, n}))
}

// ShaftDiameterDeEllipticPropagate is the form with correlated inputs (nil means independent).
func ShaftDiameterDeEllipticPropagate(values, stdDevs [9]float64, correlation [][]float64) (Propagated, error) {
	e, err := ellipticEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ShaftDiameterDeEllipticU is the form with standard deviations (inputs independent).
func ShaftDiameterDeEllipticU(ma, mm, ta, tm, se, sy, kf, kfs, n Measured) (Uncertain, error) {
	return uForm(ellipticEval, ma, mm, ta, tm, se, sy, kf, kfs, n)
}

// ShaftSafetyFactorDeGoodman gives the safety factor n of a solid round shaft
// of diameter d (m, above 0) for the Goodman form of ShaftDiameterDeGoodman.
func ShaftSafetyFactorDeGoodman(d, ma, mm, ta, tm, se, sut, kf, kfs float64) (float64, error) {
	return plain(safetyGoodmanEval([]float64{d, ma, mm, ta, tm, se, sut, kf, kfs}))
}

// ShaftSafetyFactorDeGoodmanPropagate is the form with correlated inputs (nil means independent).
func ShaftSafetyFactorDeGoodmanPropagate(values, stdDevs [9]float64, correlation [][]float64) (Propagated, error) {
	e, err := safetyGoodmanEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ShaftSafetyFactorDeGoodmanU is the form with standard deviations (inputs independent).
func ShaftSafetyFactorDeGoodmanU(d, ma, mm, ta, tm, se, sut, kf, kfs Measured) (Uncertain, error) {
	return uForm(safetyGoodmanEval, d, ma, mm, ta, tm, se, sut, kf, kfs)
}

// ShaftSafetyFactorDeElliptic gives the safety factor n of a solid round shaft
// of diameter d (m) for the elliptic form of ShaftDiameterDeElliptic.
func ShaftSafetyFactorDeElliptic(d, ma, mm, ta, tm, se, sy, kf, kfs float64) (float64, error) {
	return plain(safetyEllipticEval([]float64{d, ma, mm, ta, tm, se, sy, kf, kfs}))
}

// ShaftSafetyFactorDeEllipticPropagate is the form with correlated inputs (nil means independent).
func ShaftSafetyFactorDeEllipticPropagate(values, stdDevs [9]float64, correlation [][]float64) (Propagated, error) {
	e, err := safetyEllipticEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ShaftSafetyFactorDeEllipticU is the form with standard deviations (inputs independent).
func ShaftSafetyFactorDeEllipticU(d, ma, mm, ta, tm, se, sy, kf, kfs Measured) (Uncertain, error) {
	return uForm(safetyEllipticEval, d, ma, mm, ta, tm, se, sy, kf, kfs)
}

func bendingEval(v []float64) (eval, error) {
	names := []string{"wt", "b", "m", "y", "k"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v, names); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return x[4].mul(x[0]).div(x[1].mul(x[2]).mul(x[3])).eval(), nil
}

// GearToothBendingStress gives the Lewis bending stress (Pa) of a spur gear
// tooth: sigma = k Wt / (b m Y). wt in N, b and m in m, y the form factor and
// k the product of the load factors; all above 0.
func GearToothBendingStress(wt, b, m, y, k float64) (float64, error) {
	return plain(bendingEval([]float64{wt, b, m, y, k}))
}

// GearToothBendingStressPropagate is the form with correlated inputs (nil means independent).
func GearToothBendingStressPropagate(values, stdDevs [5]float64, correlation [][]float64) (Propagated, error) {
	e, err := bendingEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// GearToothBendingStressU is the form with standard deviations (inputs independent).
func GearToothBendingStressU(wt, b, m, y, k Measured) (Uncertain, error) {
	return uForm(bendingEval, wt, b, m, y, k)
}

func gearContactEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"wt", "b", "d1", "d2", "pressure_angle", "ze", "k"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[:3], []string{"wt", "b", "d1"}); err != nil {
		return eval{}, err
	}
	if err := allPositive(v[5:], []string{"ze", "k"}); err != nil {
		return eval{}, err
	}
	angleOK := v[4] > 0 && v[4] < math.Pi/2
	if v[3] == 0 || !angleOK || 1/v[2]+1/v[3] <= 0 {
		if angleOK {
			return eval{}, outOfRange("d2")
		}
		return eval{}, outOfRange("pressure_angle")
	}
	x := dvars(v)
	curv := x[2].inv().add(x[3].inv())
	r := x[6].k(2).mul(x[6]).mul(x[0]).mul(curv).div(x[1].mul(x[4].sin()).mul(x[4].cos()))
	return x[5].mul(r.sqrt()).eval(), nil
}

// GearToothContactStress gives the Hertz contact stress (Pa) at the pitch
// point of two spur gears: sigma_H = ZE sqrt(2 k Wt (1/d1 + 1/d2) / (b sin(pa) cos(pa))).
// wt in N, b, d1, d2 in m (an internal gear has a negative d2), pressureAngle
// in rad, ze in sqrt(Pa), k the product of the load factors.
func GearToothContactStress(wt, b, d1, d2, pressureAngle, ze, k float64) (float64, error) {
	return plain(gearContactEval([]float64{wt, b, d1, d2, pressureAngle, ze, k}))
}

// GearToothContactStressPropagate is the form with correlated inputs (nil means independent).
func GearToothContactStressPropagate(values, stdDevs [7]float64, correlation [][]float64) (Propagated, error) {
	e, err := gearContactEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// GearToothContactStressU is the form with standard deviations (inputs independent).
func GearToothContactStressU(wt, b, d1, d2, pressureAngle, ze, k Measured) (Uncertain, error) {
	return uForm(gearContactEval, wt, b, d1, d2, pressureAngle, ze, k)
}

func elasticEval(v []float64) (eval, error) {
	if err := checkFinite(v, []string{"e1", "nu1", "e2", "nu2"}); err != nil {
		return eval{}, err
	}
	if err := allPositive([]float64{v[0], v[2]}, []string{"e1", "e2"}); err != nil {
		return eval{}, err
	}
	for _, c := range []struct {
		i int
		n string
	}{{1, "nu1"}, {3, "nu2"}} {
		if v[c.i] <= -1 || v[c.i] > 0.5 {
			return eval{}, outOfRange(c.n)
		}
	}
	x := dvars(v)
	one := x[0].k(1)
	c := one.sub(x[1].mul(x[1])).div(x[0]).add(one.sub(x[3].mul(x[3])).div(x[2]))
	return one.div(one.k(math.Pi).mul(c)).sqrt().eval(), nil
}

// ElasticCoefficient gives ZE = sqrt(1 / (pi ((1 - nu1^2)/E1 + (1 - nu2^2)/E2)))
// in sqrt(Pa). e1 and e2 are in Pa (above 0); nu1 and nu2 are above -1 and at most 1/2.
func ElasticCoefficient(e1, nu1, e2, nu2 float64) (float64, error) {
	return plain(elasticEval([]float64{e1, nu1, e2, nu2}))
}

// ElasticCoefficientPropagate is the form with correlated inputs (nil means independent).
func ElasticCoefficientPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := elasticEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// ElasticCoefficientU is the form with standard deviations (inputs independent).
func ElasticCoefficientU(e1, nu1, e2, nu2 Measured) (Uncertain, error) {
	return uForm(elasticEval, e1, nu1, e2, nu2)
}

// EquivalentLoad is the equivalent radial load of a bearing and a flag for the lower bound.
type EquivalentLoad struct {
	// Load is the larger of X V Fr + Y Fa and V Fr, in N.
	Load float64
	// Floored is true when V Fr is the larger and was used.
	Floored bool
}

func loadEval(v []float64) (eval, bool, error) {
	if err := checkFinite(v, []string{"fr", "fa", "x", "y", "v"}); err != nil {
		return eval{}, false, err
	}
	for i, n := range []string{"fr", "fa", "x", "y"} {
		if v[i] < 0 {
			return eval{}, false, outOfRange(n)
		}
	}
	if err := allPositive(v[4:], []string{"v"}); err != nil {
		return eval{}, false, err
	}
	fr, fa, x, y, rot := v[0], v[1], v[2], v[3], v[4]
	formula := x*rot*fr + y*fa
	floor := rot * fr
	floored := floor > formula
	e := eval{value: formula, grad: []float64{x * rot, y, rot * fr, fa, x * fr}}
	if floored {
		e = eval{value: floor, grad: []float64{rot, 0, 0, 0, fr}}
	}
	if fr > 0 {
		e.seams = []seam{{
			dist: formula - floor,
			grad: []float64{(x - 1) * rot, y, rot * fr, fa, (x - 1) * fr},
			name: "X V Fr + Y Fa equals V Fr (lower bound)",
		}}
	}
	return e, floored, nil
}

// BearingEquivalentRadialLoad gives P = X V Fr + Y Fa, not smaller than V Fr
// (the larger of the two is returned and Floored says when V Fr was used).
// fr and fa are loads in N (at least 0), x and y the factors of the caller (at
// least 0), v the rotation factor (above 0). The load is in N.
func BearingEquivalentRadialLoad(fr, fa, x, y, v float64) (EquivalentLoad, error) {
	e, floored, err := loadEval([]float64{fr, fa, x, y, v})
	if err != nil {
		return EquivalentLoad{}, err
	}
	return EquivalentLoad{Load: e.value, Floored: floored}, nil
}

// BearingEquivalentRadialLoadPropagate is the form with correlated inputs (nil
// means independent). The lower bound is a seam: the result has the warning
// near-limit when the two values are close.
func BearingEquivalentRadialLoadPropagate(values, stdDevs [5]float64, correlation [][]float64) (Propagated, error) {
	e, _, err := loadEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// BearingEquivalentRadialLoadU is the form with standard deviations (inputs independent).
func BearingEquivalentRadialLoadU(fr, fa, x, y, v Measured) (Uncertain, error) {
	return uForm(func(v []float64) (eval, error) {
		e, _, err := loadEval(v)
		return e, err
	}, fr, fa, x, y, v)
}

func lifeEval(v []float64) (eval, error) {
	names := []string{"c10", "p", "exponent"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v, names); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	return x[0].div(x[1]).powd(x[2]).eval(), nil
}

// BearingL10Life gives the basic rating life L10 = (C/P)^a in millions of
// revolutions. c10 is the basic dynamic load rating in N, p the equivalent load
// in N, exponent the load-life exponent a; all above 0.
func BearingL10Life(c10, p, exponent float64) (float64, error) {
	return plain(lifeEval([]float64{c10, p, exponent}))
}

// BearingL10LifePropagate is the form with correlated inputs (nil means independent).
func BearingL10LifePropagate(values, stdDevs [3]float64, correlation [][]float64) (Propagated, error) {
	e, err := lifeEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// BearingL10LifeU is the form with standard deviations (inputs independent).
func BearingL10LifeU(c10, p, exponent Measured) (Uncertain, error) {
	return uForm(lifeEval, c10, p, exponent)
}

// BearingExponent gives the load-life exponent of a bearing kind from the
// settings. It fails with a BadSetting error for a value outside 3 to 4.
func BearingExponent(s Settings, kind BearingKind) (Measured, error) {
	key, m := "bearing_exponent_ball", s.BearingExponentBall
	if kind == BearingRoller {
		key, m = "bearing_exponent_roller", s.BearingExponentRoller
	}
	if !(!math.IsNaN(m.value) && !math.IsInf(m.value, 0) && m.value >= 3 && m.value <= 4) {
		return Measured{}, &Error{Kind: KindBadSetting, Argument: key}
	}
	return m, nil
}

// BearingL10LifeWith is BearingL10Life with the exponent of the settings for the bearing kind.
func BearingL10LifeWith(s Settings, kind BearingKind, c10, p float64) (float64, error) {
	a, err := BearingExponent(s, kind)
	if err != nil {
		return 0, err
	}
	return BearingL10Life(c10, p, a.value)
}

// BearingL10LifeWithU is the form of BearingL10LifeWith with standard
// deviations; the standard deviation of the exponent of the settings is added.
func BearingL10LifeWithU(s Settings, kind BearingKind, c10, p Measured) (Uncertain, error) {
	a, err := BearingExponent(s, kind)
	if err != nil {
		return Uncertain{}, err
	}
	return BearingL10LifeU(c10, p, a)
}

func hoursEval(v []float64) (eval, error) {
	names := []string{"c10", "p", "exponent", "speed"}
	if err := checkFinite(v, names); err != nil {
		return eval{}, err
	}
	if err := allPositive(v, names); err != nil {
		return eval{}, err
	}
	x := dvars(v)
	l := x[0].div(x[1]).powd(x[2])
	return l.mul(l.k(2500.0 / 9.0)).div(x[3]).eval(), nil
}

// BearingL10Hours gives the life in hours L10h = 10^6 (C/P)^a / (3600 n) for a
// speed in 1/s (above 0). The other arguments are as BearingL10Life.
func BearingL10Hours(c10, p, exponent, speed float64) (float64, error) {
	return plain(hoursEval([]float64{c10, p, exponent, speed}))
}

// BearingL10HoursPropagate is the form with correlated inputs (nil means independent).
func BearingL10HoursPropagate(values, stdDevs [4]float64, correlation [][]float64) (Propagated, error) {
	e, err := hoursEval(values[:])
	return propagate(e, err, stdDevs[:], correlation)
}

// BearingL10HoursU is the form with standard deviations (inputs independent).
func BearingL10HoursU(c10, p, exponent, speed Measured) (Uncertain, error) {
	return uForm(hoursEval, c10, p, exponent, speed)
}

// BearingL10HoursWith is BearingL10Hours with the exponent of the settings for the bearing kind.
func BearingL10HoursWith(s Settings, kind BearingKind, c10, p, speed float64) (float64, error) {
	a, err := BearingExponent(s, kind)
	if err != nil {
		return 0, err
	}
	return BearingL10Hours(c10, p, a.value, speed)
}
