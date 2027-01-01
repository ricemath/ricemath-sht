//go:build cgo

package shtcgo

import (
	"errors"
	"testing"

	sht "ricemath.com/sht"
)

// TestLengthDetail checks the numeric fields of the C error reason.
func TestLengthDetail(t *testing.T) {
	for _, tc := range []struct {
		reason   string
		expected int
		found    int
	}{
		{"length 0, expected 3", 3, 0},
		{"length 2, expected 1", 1, 2},
		{"length 17, expected 128", 128, 17},
	} {
		var detail *sht.LengthError
		if !errors.As(lengthError("out", tc.reason), &detail) {
			t.Fatalf("not a length error: %s", tc.reason)
		}
		if detail.Name != "out" || detail.Expected != tc.expected || detail.Found != tc.found {
			t.Fatalf("lost length detail: %+v", detail)
		}
	}
	var internal *InternalError
	if !errors.As(lengthError("out", "wrong buffer length"), &internal) {
		t.Fatal("an old or malformed record must not invent zero sizes")
	}
}
