package machdesign

import (
	"errors"
	"fmt"
	"math"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

type batchCase struct {
	name, file, prefix string
	names              []string
	scalar             func([]float64) (float64, error)
	batch              func([][]float64, []float64) error
}

func batchCases() []batchCase {
	return []batchCase{
		{"octahedral", "stress.tsv", "octahedral_shear_stress", []string{"s1", "s2", "s3"},
			func(x []float64) (float64, error) { return OctahedralShearStress(x[0], x[1], x[2]) },
			func(c [][]float64, o []float64) error { return OctahedralShearStressBatch(c[0], c[1], c[2], o) }},
		{"tresca", "stress.tsv", "tresca_stress", []string{"s1", "s2", "s3"},
			func(x []float64) (float64, error) { return TrescaStress(x[0], x[1], x[2]) },
			func(c [][]float64, o []float64) error { return TrescaStressBatch(c[0], c[1], c[2], o) }},
		{"spring_stress", "mach_cbs.tsv", "spring_stress", []string{"force", "d_mean", "d"},
			func(x []float64) (float64, error) { return HelicalSpringStress(x[0], x[1], x[2]) },
			func(c [][]float64, o []float64) error { return HelicalSpringStressBatch(c[0], c[1], c[2], o) }},
		{"spring_rate", "mach_cbs.tsv", "spring_rate", []string{"g", "d", "d_mean", "na"},
			func(x []float64) (float64, error) { return HelicalSpringRate(x[0], x[1], x[2], x[3]) },
			func(c [][]float64, o []float64) error { return HelicalSpringRateBatch(c[0], c[1], c[2], c[3], o) }},
		{"bolt_torque", "mach_cbs.tsv", "bolt_torque", []string{"k", "d", "force"},
			func(x []float64) (float64, error) { return BoltTorque(x[0], x[1], x[2]) },
			func(c [][]float64, o []float64) error { return BoltTorqueBatch(c[0], c[1], c[2], o) }},
		{"gear_bending", "mach_drive.tsv", "gear_bending", []string{"wt", "b", "m", "y", "k"},
			func(x []float64) (float64, error) { return GearToothBendingStress(x[0], x[1], x[2], x[3], x[4]) },
			func(c [][]float64, o []float64) error {
				return GearToothBendingStressBatch(c[0], c[1], c[2], c[3], c[4], o)
			}},
		{"endurance", "fatigue.tsv", "endurance_limit_estimate", []string{"sut"},
			func(x []float64) (float64, error) { return EnduranceLimitEstimateWith(DefaultSettings(), x[0]) },
			func(c [][]float64, o []float64) error { return EnduranceLimitEstimateBatch(DefaultSettings(), c[0], o) }},
	}
}

func batchColumns(t *testing.T, c batchCase, n int) [][]float64 {
	t.Helper()
	rows, err := fixture.Rows(c.file, c.prefix)
	if err != nil {
		t.Fatal(err)
	}
	if len(rows) == 0 {
		t.Fatal("no fixture rows", c.prefix)
	}
	cols := make([][]float64, len(c.names))
	for k := range cols {
		cols[k] = make([]float64, n)
		for i := range cols[k] {
			cols[k][i] = rows[i%len(rows)].X[k]
		}
	}
	return cols
}

func batchInputs(cols [][]float64, i int) []float64 {
	x := make([]float64, len(cols))
	for k := range cols {
		x[k] = cols[k][i]
	}
	return x
}

// Given fixture inputs, when batch and scalar calls run, then every result has the same bits.
func TestBatchScalarBits(t *testing.T) {
	for _, c := range batchCases() {
		for _, n := range []int{0, 1, 7, 8, 9, 63, 64, 65, 1000} {
			t.Run(fmt.Sprintf("%s/%d", c.name, n), func(t *testing.T) {
				cols := batchColumns(t, c, n)
				out := make([]float64, n)
				if err := c.batch(cols, out); err != nil {
					t.Fatal(err)
				}
				for i, v := range out {
					want, err := c.scalar(batchInputs(cols, i))
					if err != nil {
						t.Fatal(err)
					}
					if math.Float64bits(v) != math.Float64bits(want) {
						t.Fatalf("element %d: %v != %v", i, v, want)
					}
				}
			})
		}
	}
}

// Given invalid elements, when a batch runs, then it reports the first scalar error and continues.
func TestBatchElementErrors(t *testing.T) {
	for _, c := range batchCases() {
		t.Run(c.name, func(t *testing.T) {
			for k := range c.names {
				for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, -math.MaxFloat64} {
					cols := batchColumns(t, c, 9)
					cols[k][0], cols[k][7], cols[k][8] = bad, bad, bad
					out := make([]float64, 9)
					err := c.batch(cols, out)
					_, want := c.scalar(batchInputs(cols, 0))
					if want == nil {
						if err != nil {
							t.Fatal(err)
						}
					} else {
						var element *BatchElementError
						if !errors.As(err, &element) || element.Index != 0 {
							t.Fatalf("first element error: %v", err)
						}
						var gotPlain, wantPlain *Error
						if !errors.As(err, &gotPlain) || !errors.As(want, &wantPlain) || *gotPlain != *wantPlain {
							t.Fatalf("error %v != %v", err, want)
						}
						if !errors.Is(err, &Error{Kind: wantPlain.Kind}) || err.Error() == "" {
							t.Fatal("error kind or message lost")
						}
					}
					for i, v := range out {
						w, e := c.scalar(batchInputs(cols, i))
						if e != nil {
							if !math.IsNaN(v) {
								t.Fatalf("element %d is not NaN", i)
							}
						} else if math.Float64bits(v) != math.Float64bits(w) {
							t.Fatalf("element %d differs", i)
						}
					}
				}
			}
			// A singleton has no later element to mask its first error.
			one := batchColumns(t, c, 1)
			one[0][0] = math.NaN()
			var singleton *BatchElementError
			singleOut := make([]float64, 1)
			if err := c.batch(one, singleOut); !errors.As(err, &singleton) || singleton.Index != 0 || !math.IsNaN(singleOut[0]) {
				t.Fatalf("singleton: %v", err)
			}
			cols := batchColumns(t, c, 1000)
			cols[0][70], cols[0][999] = math.NaN(), math.NaN()
			var first *BatchElementError
			out := make([]float64, 1000)
			if err := c.batch(cols, out); !errors.As(err, &first) || first.Index != 70 {
				t.Fatalf("first index: %v", err)
			}
			if !math.IsNaN(out[70]) || !math.IsNaN(out[999]) {
				t.Fatal("invalid elements not filled")
			}
		})
	}
}

// Given different lengths, when a batch runs, then it names the first mismatch and writes nothing.
func TestBatchLengthMismatch(t *testing.T) {
	for _, c := range batchCases() {
		t.Run(c.name, func(t *testing.T) {
			for k, name := range c.names {
				for _, n := range []int{0, 7, 9} {
					cols := batchColumns(t, c, 8)
					cols[k] = batchColumns(t, c, n)[k]
					out := append([]float64(nil), cols[0]...)
					// The result length is independent of a mismatched first input.
					if k == 0 {
						out = append([]float64(nil), batchColumns(t, c, 8)[0]...)
					}
					before := append([]float64(nil), out...)
					err := c.batch(cols, out)
					var mismatch *LengthMismatchError
					if !errors.As(err, &mismatch) || mismatch.Argument != name || mismatch.Expected != 8 || mismatch.Found != n {
						t.Fatalf("mismatch: %v", err)
					}
					if !errors.Is(err, ErrLengthMismatch) || !IsKind(err, KindLengthMismatch) || err.Error() == "" {
						t.Fatal("length kind or message lost")
					}
					for i, v := range out {
						if math.Float64bits(v) != math.Float64bits(before[i]) {
							t.Fatal("output changed")
						}
					}
				}
			}
			for _, n := range []int{0, 1, 7, 9} {
				cols := batchColumns(t, c, 8)
				var mismatch *LengthMismatchError
				if err := c.batch(cols, make([]float64, n)); !errors.As(err, &mismatch) || mismatch.Argument != c.names[0] || mismatch.Expected != n || mismatch.Found != 8 {
					t.Fatalf("output mismatch: %v", err)
				}
			}
			cols := batchColumns(t, c, 8)
			for k := range cols {
				cols[k] = cols[k][:7]
			}
			var mismatch *LengthMismatchError
			if err := c.batch(cols, make([]float64, 8)); !errors.As(err, &mismatch) || mismatch.Argument != c.names[0] {
				t.Fatalf("first mismatch: %v", err)
			}
			nils := make([][]float64, len(c.names))
			if err := c.batch(nils, nil); err != nil {
				t.Fatal(err)
			}
		})
	}
}

func TestBatchEnduranceSettings(t *testing.T) {
	c := batchCases()[6]
	cols := batchColumns(t, c, 9)
	settings := DefaultSettings()
	settings.EnduranceLimit = "missing"
	out := make([]float64, 9)
	err := EnduranceLimitEstimateBatch(settings, cols[0], out)
	var first *BatchElementError
	if !errors.As(err, &first) || first.Index != 0 || !errors.Is(err, ErrBadSetting) {
		t.Fatalf("bad settings: %v", err)
	}
	for _, v := range out {
		if !math.IsNaN(v) {
			t.Fatal("bad setting must fill every element with NaN")
		}
	}
	if err := EnduranceLimitEstimateBatch(settings, nil, nil); err != nil {
		t.Fatal("empty batch validates no elements", err)
	}
}
