// Package machdesign is a pure Go port of the ricemath-machdesign Rust crate.
package machdesign

import "fmt"

// Kind tells what is wrong with an argument or a setting.
type Kind string

// The kinds of error of a plain function.
const (
	// KindOutOfRange: an argument is outside the range where the formula holds.
	KindOutOfRange Kind = "out_of_range"
	// KindNotFinite: an input or a result is NaN or infinite.
	KindNotFinite Kind = "not_finite"
	// KindBadSetting: a setting is not finite or is outside its range.
	KindBadSetting Kind = "bad_setting"
)

// Error is the error of a plain function. Name is the argument (or the setting key).
type Error struct {
	Kind Kind
	Name string
}

// Sentinel errors for errors.Is: errors.Is(err, ErrOutOfRange) matches any Error of that kind.
var (
	ErrOutOfRange = &Error{Kind: KindOutOfRange}
	ErrNotFinite  = &Error{Kind: KindNotFinite}
	ErrBadSetting = &Error{Kind: KindBadSetting}
)

// Error gives the text, the same words as the Rust crate.
func (e *Error) Error() string {
	switch e.Kind {
	case KindOutOfRange:
		return fmt.Sprintf("argument `%s` is outside its range", e.Name)
	case KindNotFinite:
		return fmt.Sprintf("result is not finite for argument `%s`", e.Name)
	default:
		return fmt.Sprintf("setting `%s` is not finite or is outside its range", e.Name)
	}
}

// Is matches an Error with the same kind and the same name, or a sentinel with an empty name.
func (e *Error) Is(target error) bool {
	t, ok := target.(*Error)
	return ok && t.Kind == e.Kind && (t.Name == "" || t.Name == e.Name)
}
