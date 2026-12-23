package sht

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-sht/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version\s*=\s*"([^"]*)"`).FindSubmatch(b)
	if m == nil {
		t.Fatal("no version line")
	}
	if string(m[1]) != Version {
		t.Fatalf("Version %q, Cargo.toml %q", Version, m[1])
	}
}

type errCase struct {
	err      error
	sentinel error
	text     string
	as       func(error) bool
}

func errCases() []errCase {
	return []errCase{
		{
			err: &InvalidInputError{Name: "n", Reason: "must be positive"}, sentinel: ErrInvalidInput,
			text: "n: must be positive",
			as: func(e error) bool {
				var x *InvalidInputError
				return errors.As(e, &x) && x.Name == "n" && x.Reason == "must be positive"
			},
		},
		{
			err: &LengthError{Name: "out", Expected: 4, Found: 3}, sentinel: ErrLength,
			text: "out: length 3, expected 4",
			as: func(e error) bool {
				var x *LengthError
				return errors.As(e, &x) && x.Expected == 4 && x.Found == 3
			},
		},
		{
			err: &OverflowError{Function: "binomial"}, sentinel: ErrOverflow,
			text: "binomial: the value does not fit",
			as: func(e error) bool {
				var x *OverflowError
				return errors.As(e, &x) && x.Function == "binomial"
			},
		},
		{
			err: &WriteError{}, sentinel: ErrWrite,
			text: "the writer reported an error",
			as: func(e error) bool {
				var x *WriteError
				return errors.As(e, &x)
			},
		},
	}
}

func TestErrors(t *testing.T) {
	all := []error{ErrInvalidInput, ErrLength, ErrOverflow, ErrWrite}
	for _, c := range errCases() {
		wrapped := fmt.Errorf("context: %w", c.err)
		if c.err.Error() != c.text {
			t.Errorf("text %q, want %q", c.err.Error(), c.text)
		}
		if !c.as(wrapped) {
			t.Errorf("errors.As failed for %T", c.err)
		}
		for _, s := range all {
			if got, want := errors.Is(wrapped, s), errors.Is(s, c.sentinel); got != want {
				t.Errorf("%T Is %v = %v, want %v", c.err, s, got, want)
			}
		}
	}
}

func TestFixtureReader(t *testing.T) {
	tab, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(tab.Rows) != 311 {
		t.Fatalf("%d rows, want 311", len(tab.Rows))
	}
	want := []string{"function", "args", "error", "value", "scale"}
	if fmt.Sprint(tab.Columns) != fmt.Sprint(want) {
		t.Fatalf("columns %v", tab.Columns)
	}
	if tab.Col("value") != 3 || tab.Col("nope") != -1 {
		t.Fatal("Col")
	}
	vs, err := fixture.Floats(tab.Rows[0][3], ",")
	if err != nil || len(vs) != 2 || vs[1] != 2.0 {
		t.Fatalf("Floats %v %v", vs, err)
	}
}

func TestFixtureHeaderAndBadRow(t *testing.T) {
	p := filepath.Join(t.TempDir(), "a.tsv")
	if err := os.WriteFile(p, []byte("# c\nx\ty\n1\t2\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	tab, err := fixture.Read(p)
	if err != nil || fmt.Sprint(tab.Columns) != "[x y]" || len(tab.Rows) != 1 {
		t.Fatalf("%v %v", tab, err)
	}
	if err := os.WriteFile(p, []byte("x\ty\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(p); err == nil {
		t.Fatal("missing field accepted")
	}
}

func TestFixtureFloat(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("dash")
	}
	for _, s := range []string{"nan", "inf", "-inf", "1.5"} {
		if _, ok, err := fixture.Float(s); !ok || err != nil {
			t.Fatal(s)
		}
	}
	if v, err := fixture.Floats("-", ","); v != nil || err != nil {
		t.Fatal("empty list")
	}
}
