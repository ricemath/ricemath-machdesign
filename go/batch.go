package machdesign

import (
	"fmt"
	"math"
)

// LengthMismatchError reports an input whose length differs from the output.
// No output is written on this error. Use errors.Is with ErrLengthMismatch.
type LengthMismatchError struct {
	// Argument is the first input whose length differs from out.
	Argument string
	// Expected is the output length.
	Expected int
	// Found is the input length.
	Found int
}

// Error describes the mismatched input and the output length.
func (e *LengthMismatchError) Error() string {
	return fmt.Sprintf("slice `%s` has length %d, the result slice has length %d", e.Argument, e.Found, e.Expected)
}

// Unwrap gives the length error kind and argument for errors.Is and errors.As.
func (e *LengthMismatchError) Unwrap() error {
	return &Error{Kind: KindLengthMismatch, Argument: e.Argument}
}

// BatchElementError reports the first invalid element of a batch.
// Every invalid element is filled with NaN; valid elements are still computed.
type BatchElementError struct {
	// Index is the zero-based index of the first invalid element.
	Index int
	// Err is the scalar call's error, available through errors.Is and errors.As.
	Err error
}

// Error describes the first invalid element and its scalar error.
func (e *BatchElementError) Error() string {
	return fmt.Sprintf("element %d: %v", e.Index, e.Err)
}

// Unwrap gives the scalar error.
func (e *BatchElementError) Unwrap() error { return e.Err }

func runBatch(names []string, inputs [][]float64, out []float64, scalar func([]float64) (float64, error)) error {
	for k, input := range inputs {
		if len(input) != len(out) {
			return &LengthMismatchError{Argument: names[k], Expected: len(out), Found: len(input)}
		}
	}
	// The largest batch call has five inputs. One fixed buffer holds an element.
	var values [5]float64
	var first error
	for i := range out {
		for k, input := range inputs {
			values[k] = input[i]
		}
		v, err := scalar(values[:len(inputs)])
		if err != nil {
			out[i] = math.NaN()
			if first == nil {
				first = &BatchElementError{Index: i, Err: err}
			}
		} else {
			out[i] = v
		}
	}
	return first
}

// OctahedralShearStressBatch applies OctahedralShearStress to each element and writes the results into out.
// All slices must have the same length; empty slices succeed. Length mismatches
// write nothing. Invalid elements become NaN; a BatchElementError reports the
// first invalid index and wraps its scalar error while remaining elements run.
// Inputs and out must not overlap in memory.
func OctahedralShearStressBatch(s1, s2, s3, out []float64) error {
	return runBatch([]string{"s1", "s2", "s3"}, [][]float64{s1, s2, s3}, out, func(x []float64) (float64, error) {
		return OctahedralShearStress(x[0], x[1], x[2])
	})
}

// TrescaStressBatch applies TrescaStress to each element and writes the results into out.
// All slices must have the same length; empty slices succeed. Length mismatches
// write nothing. Invalid elements become NaN; a BatchElementError reports the
// first invalid index and wraps its scalar error while remaining elements run.
// Inputs and out must not overlap in memory.
func TrescaStressBatch(s1, s2, s3, out []float64) error {
	return runBatch([]string{"s1", "s2", "s3"}, [][]float64{s1, s2, s3}, out, func(x []float64) (float64, error) {
		return TrescaStress(x[0], x[1], x[2])
	})
}

// HelicalSpringStressBatch applies HelicalSpringStress to each element and writes the results into out.
// All slices must have the same length; empty slices succeed. Length mismatches
// write nothing. Invalid elements become NaN; a BatchElementError reports the
// first invalid index and wraps its scalar error while remaining elements run.
// Inputs and out must not overlap in memory.
func HelicalSpringStressBatch(force, dMean, d, out []float64) error {
	return runBatch([]string{"force", "d_mean", "d"}, [][]float64{force, dMean, d}, out, func(x []float64) (float64, error) {
		return HelicalSpringStress(x[0], x[1], x[2])
	})
}

// HelicalSpringRateBatch applies HelicalSpringRate to each element and writes the results into out.
// All slices must have the same length; empty slices succeed. Length mismatches
// write nothing. Invalid elements become NaN; a BatchElementError reports the
// first invalid index and wraps its scalar error while remaining elements run.
// Inputs and out must not overlap in memory.
func HelicalSpringRateBatch(g, d, dMean, na, out []float64) error {
	return runBatch([]string{"g", "d", "d_mean", "na"}, [][]float64{g, d, dMean, na}, out, func(x []float64) (float64, error) {
		return HelicalSpringRate(x[0], x[1], x[2], x[3])
	})
}

// BoltTorqueBatch applies BoltTorque to each element and writes the results into out.
// All slices must have the same length; empty slices succeed. Length mismatches
// write nothing. Invalid elements become NaN; a BatchElementError reports the
// first invalid index and wraps its scalar error while remaining elements run.
// Inputs and out must not overlap in memory.
func BoltTorqueBatch(k, d, force, out []float64) error {
	return runBatch([]string{"k", "d", "force"}, [][]float64{k, d, force}, out, func(x []float64) (float64, error) {
		return BoltTorque(x[0], x[1], x[2])
	})
}

// GearToothBendingStressBatch applies GearToothBendingStress to each element and writes the results into out.
// All slices must have the same length; empty slices succeed. Length mismatches
// write nothing. Invalid elements become NaN; a BatchElementError reports the
// first invalid index and wraps its scalar error while remaining elements run.
// Inputs and out must not overlap in memory.
func GearToothBendingStressBatch(wt, b, m, y, k, out []float64) error {
	return runBatch([]string{"wt", "b", "m", "y", "k"}, [][]float64{wt, b, m, y, k}, out, func(x []float64) (float64, error) {
		return GearToothBendingStress(x[0], x[1], x[2], x[3], x[4])
	})
}

// EnduranceLimitEstimateBatch applies EnduranceLimitEstimateWith to each element and writes the results into out.
// All slices must have the same length; empty slices succeed. Length mismatches
// write nothing. Invalid elements become NaN; a BatchElementError reports the
// first invalid index and wraps its scalar error while remaining elements run.
// Inputs and out must not overlap in memory.
func EnduranceLimitEstimateBatch(settings Settings, sut, out []float64) error {
	return runBatch([]string{"sut"}, [][]float64{sut}, out, func(x []float64) (float64, error) {
		return EnduranceLimitEstimateWith(settings, x[0])
	})
}
