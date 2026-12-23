package sht

// The replay helper: the Go port of tests/common/mod.rs. It reads tests/fixtures/values.tsv and
// replays the rows of one function. The rules of the Rust helpers hold here:
//   - rows(function): the rows of one function; a function with no row fails.
//   - each row has arguments, and has an error kind or a value, not both;
//   - the scale field has no ';';
//   - list(text): the items of a list with commas; an empty item is skipped.
//
// No tolerance is widened: each test gives the tolerance formula of its Rust test.

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sht/go/internal/fixture"
)

// reporter is the part of testing.TB that the replay uses. A test can give a fake to check the
// failure message.
type reporter interface {
	Helper()
	Errorf(format string, args ...any)
	Fatalf(format string, args ...any)
}

// fixtureRow is one row of values.tsv.
type fixtureRow struct {
	args    []string
	errKind string
	value   string
	scale   string
}

// replayReport is the result of a replay.
type replayReport struct {
	rows      int
	errorRows int
	worst     float64
}

func (r replayReport) String() string {
	return fmt.Sprintf("rows=%d error_rows=%d worst_error=%g", r.rows, r.errorRows, r.worst)
}

// rows gives the rows of one function.
func rows(t reporter, function string) []fixtureRow {
	t.Helper()
	table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", "values.tsv"))
	if err != nil {
		t.Fatalf("fixture: %v", err)
		return nil
	}
	var found []fixtureRow
	for _, c := range table.Rows {
		if c[0] != function {
			continue
		}
		found = append(found, fixtureRow{args: strings.Split(c[1], ";"), errKind: c[2], value: c[3], scale: c[4]})
	}
	if len(found) == 0 {
		t.Fatalf("no fixture rows for %s", function)
		return nil
	}
	for _, r := range found {
		whole := len(r.args) > 0 && (r.errKind == "" || r.value == "")
		if !whole || strings.Contains(r.scale, ";") {
			t.Fatalf("%s: row is not whole: %v", function, r)
			return nil
		}
	}
	return found
}

// list gives the items of a list with commas.
func list(text string) ([]float64, error) {
	var out []float64
	for _, item := range strings.Split(text, ",") {
		if item == "" {
			continue
		}
		v, ok, err := fixture.Float(item)
		if err != nil || !ok {
			return nil, fmt.Errorf("list item %q", item)
		}
		out = append(out, v)
	}
	return out, nil
}

// mustList is list for a text that the test knows to be a list.
func mustList(t testing.TB, text string) []float64 {
	t.Helper()
	v, err := list(text)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// number parses one argument.
func number(s string) (float64, error) { return strconv.ParseFloat(s, 64) }

// integer parses one argument that is an integer.
func integer(s string) (int, error) { return strconv.Atoi(s) }

// scaleOf gives the scale of a row, or 0 when the field is empty.
func scaleOf(r fixtureRow) float64 {
	if r.scale == "" {
		return 0
	}
	v, err := number(r.scale)
	if err != nil {
		return math.NaN()
	}
	return v
}

// kindMatches reports whether err has the error kind that a fixture names. A kind is written as
// InvalidInput, invalid_input, Length and so on.
func kindMatches(err error, kind string) bool {
	k := strings.ToLower(strings.ReplaceAll(kind, "_", ""))
	switch k {
	case "invalidinput":
		return errors.Is(err, ErrInvalidInput)
	case "length":
		return errors.Is(err, ErrLength)
	case "overflow":
		return errors.Is(err, ErrOverflow)
	case "write":
		return errors.Is(err, ErrWrite)
	}
	return false
}

// errorRowOK checks an error row by error kind and input name. The value field of an error row
// is empty or names the input.
func errorRowOK(err error, r fixtureRow) error {
	if err == nil {
		return fmt.Errorf("no error, want %s", r.errKind)
	}
	if !kindMatches(err, r.errKind) {
		return fmt.Errorf("error %v, want kind %s", err, r.errKind)
	}
	var in *InvalidInputError
	var ln *LengthError
	name := ""
	switch {
	case errors.As(err, &in):
		name = in.Name
	case errors.As(err, &ln):
		name = ln.Name
	}
	if r.value != "" && name != r.value {
		return fmt.Errorf("error names %q, want %q", name, r.value)
	}
	return nil
}

// replayRows runs check on each row of a function. A check gives the worst error of the row and a
// failure. All failures go into one Errorf that starts with "failed rows".
func replayRows(t reporter, function string, check func(r fixtureRow) (float64, error)) replayReport {
	t.Helper()
	rep := replayReport{}
	var failed []string
	for i, r := range rows(t, function) {
		rep.rows++
		var worst float64
		var err error
		if r.errKind != "" {
			rep.errorRows++
			_, callErr := callOnce(check, r)
			err = errorRowOK(callErr, r)
		} else {
			worst, err = check(r)
		}
		if worst > rep.worst || math.IsNaN(worst) {
			rep.worst = worst
		}
		if err != nil {
			failed = append(failed, fmt.Sprintf("row %d (%s %s): %v", i, function, strings.Join(r.args, ";"), err))
		}
	}
	if len(failed) > 0 {
		t.Errorf("failed rows: %d of %d\n%s", len(failed), rep.rows, strings.Join(failed, "\n"))
	}
	return rep
}

// callOnce runs the check of an error row; the error of the function is the result.
func callOnce(check func(fixtureRow) (float64, error), r fixtureRow) (float64, error) {
	w, err := check(r)
	return w, err
}

// replayLists replays a function whose value is a list of floats. call gets the argument texts and
// gives the values; limit gives the allowed error from the scale and the expected value. A strict
// comparison uses "<", the other "<=".
func replayLists[T Float](
	t reporter, function string, strict bool,
	call func(args []string) ([]T, error),
	limit func(scale, expected float64) float64,
) replayReport {
	t.Helper()
	return replayRows(t, function, func(r fixtureRow) (float64, error) {
		got, err := call(r.args)
		if r.errKind != "" || err != nil {
			return 0, err
		}
		want, lerr := list(r.value)
		if lerr != nil {
			return 0, lerr
		}
		if len(got) != len(want) {
			return 0, fmt.Errorf("%d values, want %d", len(got), len(want))
		}
		worst := 0.0
		for i, g := range got {
			diff := math.Abs(float64(g) - want[i])
			lim := limit(scaleOf(r), want[i])
			if !(diff <= lim) || (strict && !(diff < lim)) {
				return diff, fmt.Errorf("item %d: got %v want %v (limit %g)", i, float64(g), want[i], lim)
			}
			worst = max(worst, diff)
		}
		return worst, nil
	})
}

// floatArgs parses all argument texts as numbers.
func floatArgs(args []string) ([]float64, error) {
	out := make([]float64, len(args))
	for i, a := range args {
		v, err := number(a)
		if err != nil {
			return nil, err
		}
		out[i] = v
	}
	return out, nil
}

// typeName names T for a log line.
func typeName[T Float]() string {
	if is32[T]() {
		return "float32"
	}
	return "float64"
}

// TestReplayReportsFailedRows: a function that returns o * (1 + 1e-6) fails and the message starts
// with "failed rows".
func TestReplayReportsFailedRows(t *testing.T) {
	var fake failRecorder
	rep := replayLists(&fake, "gauss_legendre_rings", false,
		func(args []string) ([]float64, error) {
			n, err := integer(args[0])
			if err != nil {
				return nil, err
			}
			z, w := make([]float64, n), make([]float64, n)
			if err := GaussLegendreRings(z, w); err != nil {
				return nil, err
			}
			out := append(z, w...)
			for i := range out {
				out[i] *= 1 + 1e-6
			}
			return out, nil
		},
		func(_, _ float64) float64 { return 8 * epsilon[float64]() })
	if len(fake.errors) != 1 || !strings.HasPrefix(fake.errors[0], "failed rows") {
		t.Fatalf("messages %q", fake.errors)
	}
	if rep.rows != 8 {
		t.Fatalf("rows %d", rep.rows)
	}
}

// TestReplayFailsWithoutRows: a function with no row fails.
func TestReplayFailsWithoutRows(t *testing.T) {
	var fake failRecorder
	rows(&fake, "no_such_function")
	if len(fake.fatals) != 1 || !strings.Contains(fake.fatals[0], "no fixture rows") {
		t.Fatalf("messages %q", fake.fatals)
	}
}

// TestReplayChecksErrorRows: an error row is checked by error kind and input name.
func TestReplayChecksErrorRows(t *testing.T) {
	row := fixtureRow{args: []string{"x"}, errKind: "invalid_input", value: "cosine"}
	if err := errorRowOK(&InvalidInputError{Name: "cosine"}, row); err != nil {
		t.Fatal(err)
	}
	if errorRowOK(&InvalidInputError{Name: "m"}, row) == nil {
		t.Fatal("wrong name accepted")
	}
	if errorRowOK(&LengthError{Name: "cosine"}, row) == nil {
		t.Fatal("wrong kind accepted")
	}
	if errorRowOK(nil, row) == nil {
		t.Fatal("missing error accepted")
	}
}

type failRecorder struct {
	errors []string
	fatals []string
}

func (f *failRecorder) Helper() {}

func (f *failRecorder) Errorf(format string, args ...any) {
	f.errors = append(f.errors, fmt.Sprintf(format, args...))
}

func (f *failRecorder) Fatalf(format string, args ...any) {
	f.fatals = append(f.fatals, fmt.Sprintf(format, args...))
}
