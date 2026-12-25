package machdesign_test

import (
	"errors"
	"math"
	"os"
	"regexp"
	"sort"
	"strings"
	"testing"

	md "github.com/ricemath/ricemath-machdesign/go"
	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(1, math.Abs(b)) }

type plain func(v []float64) (float64, error)

var plains = map[string]plain{
	"spring_direct_shear_factor": func(v []float64) (float64, error) { return md.HelicalSpringDirectShearFactor(v[0]) },
	"spring_stress":              func(v []float64) (float64, error) { return md.HelicalSpringStress(v[0], v[1], v[2]) },
	"spring_stress_k":            func(v []float64) (float64, error) { return md.HelicalSpringStressK(v[0], v[1], v[2], v[3]) },
	"spring_rate":                func(v []float64) (float64, error) { return md.HelicalSpringRate(v[0], v[1], v[2], v[3]) },
}

var props = map[string]func(v, s []float64, c [][]float64) (md.Propagated, error){
	"spring_direct_shear_factor": md.HelicalSpringDirectShearFactorPropagate,
	"spring_stress":              md.HelicalSpringStressPropagate,
	"spring_stress_k":            md.HelicalSpringStressKPropagate,
	"spring_rate":                md.HelicalSpringRatePropagate,
}

func TestReplaySpring(t *testing.T) {
	rows, err := fixture.Load("mach_cbs.tsv")
	if err != nil {
		t.Fatal(err)
	}
	n := 0
	for _, r := range rows {
		f, ok := plains[r.Name]
		if !ok {
			continue
		}
		n++
		got, err := f(r.Inputs)
		if err != nil || !near(got, r.Result) {
			t.Errorf("%s %v: got %v, %v want %v", r.Name, r.Inputs, got, err, r.Result)
		}
		p, err := props[r.Name](r.Inputs, make([]float64, len(r.Inputs)), nil)
		if err != nil {
			t.Fatal(err)
		}
		for i, g := range r.Grad {
			if !near(p.Gradient[i], g) {
				t.Errorf("%s gradient %d: got %v want %v", r.Name, i, p.Gradient[i], g)
			}
		}
	}
	if n == 0 {
		t.Fatal("no spring rows found in the reference data")
	}
}

func TestInvalidInputs(t *testing.T) {
	nan := math.NaN()
	cases := map[string]struct {
		err  error
		kind error
		name string
	}{}
	_, e1 := md.HelicalSpringDirectShearFactor(0)
	_, e2 := md.HelicalSpringStress(nan, 0.016, 0.002)
	_, e3 := md.HelicalSpringStressK(1, 0.016, 0.002, -1)
	_, e4 := md.HelicalSpringRate(8e10, 0, 0.016, 10)
	_, e5 := md.HelicalSpringActiveCoils(md.EndSquared, 2)
	_, e6 := md.HelicalSpringSolidLength(md.EndPlain, 0.002, -1)
	_, e7 := md.HelicalSpringSurgeFrequency(md.HoldBoth, 8e10, 0.002, 0.016, 10, 0)
	cases["c"] = struct {
		err  error
		kind error
		name string
	}{e1, md.ErrOutOfRange, "c"}
	cases["force"] = struct {
		err  error
		kind error
		name string
	}{e2, md.ErrNotFinite, "force"}
	cases["k"] = struct {
		err  error
		kind error
		name string
	}{e3, md.ErrOutOfRange, "k"}
	cases["d"] = struct {
		err  error
		kind error
		name string
	}{e4, md.ErrOutOfRange, "d"}
	cases["nt"] = struct {
		err  error
		kind error
		name string
	}{e5, md.ErrOutOfRange, "nt"}
	cases["nt2"] = struct {
		err  error
		kind error
		name string
	}{e6, md.ErrOutOfRange, "nt"}
	cases["rho"] = struct {
		err  error
		kind error
		name string
	}{e7, md.ErrOutOfRange, "rho"}
	for k, c := range cases {
		var e *md.Error
		if !errors.Is(c.err, c.kind) || !errors.As(c.err, &e) || e.Name != c.name {
			t.Errorf("%s: wrong error %v", k, c.err)
		}
	}
}

func TestUncertain(t *testing.T) {
	u, err := md.HelicalSpringStressU(md.Exact(100), md.Exact(0.016), md.Measured{Value: 0.002, StdDev: 1e-5})
	if err != nil || u.StdDev <= 0 || !near(u.Value, 541126806.512444141) {
		t.Fatalf("got %v %v", u, err)
	}
	if _, err := md.NewMeasured(1, -1); !errors.Is(err, md.ErrBadStdDev) {
		t.Errorf("negative std dev: %v", err)
	}
	v, s := []float64{100, 0.016, 0.002}, []float64{1, 1, 1}
	_, err = md.HelicalSpringStressPropagate(v, s, [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}})
	if !errors.Is(err, md.ErrBadCorrelation) {
		t.Errorf("bad correlation: %v", err)
	}
	if _, err = md.HelicalSpringStressPropagate(v, []float64{-1, 0, 0}, nil); !errors.Is(err, md.ErrBadStdDev) {
		t.Errorf("bad std dev: %v", err)
	}
}

// TestHeaderCoverage reads the C header: no count is typed here.
func TestHeaderCoverage(t *testing.T) {
	text, err := os.ReadFile(fixture.Path("capi", "include", "ricemath_machdesign.h"))
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, m := range regexp.MustCompile(`rm_machdesign_([a-z0-9_]+)\(`).FindAllStringSubmatch(string(text), -1) {
		names = append(names, m[1])
	}
	if len(names) == 0 {
		t.Fatal("no function found in the C header")
	}
	inHeader := map[string]bool{}
	var open []string
	for _, n := range names {
		inHeader[n] = true
		if !md.Implemented[n] && !strings.HasSuffix(n, "_batch") {
			open = append(open, n)
		}
	}
	for n := range md.Implemented {
		if !inHeader[n] {
			t.Errorf("%s is implemented but not in the header", n)
		}
	}
	// A module is complete only when every header name of it is implemented.
	for _, n := range names {
		if strings.HasPrefix(n, "helical_spring") && !md.Implemented[n] && !strings.HasSuffix(n, "_batch") {
			t.Errorf("spring function %s is open", n)
		}
	}
	sort.Strings(open)
	t.Logf("%d of %d header names are open (modules not ported yet)", len(open), len(inHeader))
}
