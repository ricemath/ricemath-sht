package sht

import (
	"errors"
	"fmt"
)

// Sentinel errors, one for each variant of the Rust Error.
var (
	// ErrInvalidInput matches an InvalidInputError.
	ErrInvalidInput = errors.New("invalid input")
	// ErrLength matches a LengthError.
	ErrLength = errors.New("wrong length")
	// ErrOverflow matches an OverflowError.
	ErrOverflow = errors.New("overflow")
	// ErrWrite matches a WriteError.
	ErrWrite = errors.New("write error")
)

// InvalidInputError means that an argument breaks an input rule.
type InvalidInputError struct {
	// Name is the name of the argument.
	Name string
	// Reason is the rule that the argument breaks.
	Reason string
}

// Error gives the text of the Rust Display.
func (e *InvalidInputError) Error() string { return e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// LengthError means that a slice has the wrong length.
type LengthError struct {
	// Name is the name of the argument.
	Name string
	// Expected is the smallest length that is correct.
	Expected int
	// Found is the length of the slice.
	Found int
}

// Error gives the text of the Rust Display.
func (e *LengthError) Error() string {
	return fmt.Sprintf("%s: length %d, expected %d", e.Name, e.Found, e.Expected)
}

// Is reports whether target is ErrLength.
func (e *LengthError) Is(target error) bool { return target == ErrLength }

// OverflowError means that a result does not fit in its type.
type OverflowError struct {
	// Function is the name of the function.
	Function string
}

// Error gives the text of the Rust Display.
func (e *OverflowError) Error() string { return e.Function + ": the value does not fit" }

// Is reports whether target is ErrOverflow.
func (e *OverflowError) Is(target error) bool { return target == ErrOverflow }

// WriteError means that the writer of the caller reported an error.
type WriteError struct{}

// Error gives the text of the Rust Display.
func (e *WriteError) Error() string { return "the writer reported an error" }

// Is reports whether target is ErrWrite.
func (e *WriteError) Is(target error) bool { return target == ErrWrite }
