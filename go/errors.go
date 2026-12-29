// Package machdesign is a pure Go port of the ricemath-machdesign Rust crate:
// formulas of machine design with an error for each bad input and, for many
// functions, a form that carries a standard deviation.
package machdesign

import (
	"errors"
	"fmt"
)

// Kind names the reason of an error.
type Kind int

// The kinds of error. They match the kinds of the Rust crate.
const (
	// KindOutOfRange: an argument is outside the range where the formula holds.
	KindOutOfRange Kind = iota + 1
	// KindNotFinite: an input or a result is NaN or infinite.
	KindNotFinite
	// KindBadSetting: a setting is not finite or is outside its range.
	KindBadSetting
	// KindBadStdDev: a standard deviation is negative, infinite or NaN.
	KindBadStdDev
	// KindBadCorrelation: a correlation matrix is not valid.
	KindBadCorrelation
	// KindUnavailable: the uncertainty cannot be given at this point.
	KindUnavailable
	// KindLengthMismatch: an input slice length differs from the output length.
	KindLengthMismatch
)

func (k Kind) String() string {
	switch k {
	case KindOutOfRange:
		return "OutOfRange"
	case KindNotFinite:
		return "NotFinite"
	case KindBadSetting:
		return "BadSetting"
	case KindBadStdDev:
		return "BadStdDev"
	case KindBadCorrelation:
		return "BadCorrelation"
	case KindLengthMismatch:
		return "LengthMismatch"
	case KindUnavailable:
		return "Unavailable"
	}
	return "Unknown"
}

// Error is the error of each function of this package. Use errors.Is with one
// of the Err values to test the kind, and errors.As to read Kind and Argument.
type Error struct {
	// Kind is the reason of the error.
	Kind Kind
	// Argument is the name of the argument (or the setting key) that caused it.
	// It is empty when no single argument is the cause.
	Argument string
	// Reason is a short text for the kinds BadCorrelation and Unavailable.
	Reason string
}

// The values to use with errors.Is.
var (
	ErrOutOfRange     = &Error{Kind: KindOutOfRange}
	ErrNotFinite      = &Error{Kind: KindNotFinite}
	ErrBadSetting     = &Error{Kind: KindBadSetting}
	ErrBadStdDev      = &Error{Kind: KindBadStdDev}
	ErrBadCorrelation = &Error{Kind: KindBadCorrelation}
	ErrUnavailable    = &Error{Kind: KindUnavailable}
	// ErrLengthMismatch matches a LengthMismatchError through errors.Is.
	ErrLengthMismatch = &Error{Kind: KindLengthMismatch}
)

// Error gives the same words as the Rust crate.
func (e *Error) Error() string {
	switch e.Kind {
	case KindLengthMismatch:
		return "slice lengths differ"
	case KindOutOfRange:
		return fmt.Sprintf("argument `%s` is outside its range", e.Argument)
	case KindNotFinite:
		return fmt.Sprintf("result is not finite for argument `%s`", e.Argument)
	case KindBadSetting:
		return fmt.Sprintf("setting `%s` is not finite or is outside its range", e.Argument)
	case KindBadStdDev:
		if e.Argument == "" {
			return "std_dev is negative, infinite or NaN"
		}
		return fmt.Sprintf("std_dev of input `%s` is negative, infinite or NaN", e.Argument)
	case KindBadCorrelation:
		return "correlation matrix " + e.Reason
	case KindUnavailable:
		return "uncertainty is not available: " + e.Reason
	}
	return "unknown error"
}

// Is matches an error with the values above by kind only.
func (e *Error) Is(target error) bool {
	t, ok := target.(*Error)
	return ok && t.Argument == "" && t.Reason == "" && t.Kind == e.Kind
}

func outOfRange(arg string) error { return &Error{Kind: KindOutOfRange, Argument: arg} }
func notFinite(arg string) error  { return &Error{Kind: KindNotFinite, Argument: arg} }

// IsKind reports whether err holds an *Error of kind k.
func IsKind(err error, k Kind) bool {
	var e *Error
	return errors.As(err, &e) && e.Kind == k
}
