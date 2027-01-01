package sht

import (
	"fmt"
	"regexp"
	"strings"
	"testing"
)

const uncertaintyDeferralsHeading = "## Forms with uncertainty that are not in this language yet\n"

func uncertaintyDeferrals(document string, rustNames map[string]bool, goFunctions map[string]any) (map[string]bool, error) {
	_, section, found := strings.Cut(document, uncertaintyDeferralsHeading)
	if !found {
		return nil, fmt.Errorf("missing uncertainty deferrals table")
	}
	section, _, _ = strings.Cut(section, "\n## ")
	deferred := map[string]bool{}
	rows := regexp.MustCompile("(?m)^\\| `([^`]+)` \\| ([^|]+) \\|$")
	for _, row := range rows.FindAllStringSubmatch(section, -1) {
		name, reason := row[1], row[2]
		base := strings.TrimSuffix(name, "_u")
		if base == name {
			base = strings.TrimSuffix(name, "_propagate")
		}
		if base == name || !rustNames[name] || goFunctions[base] == nil || goFunctions[name] != nil || deferred[name] {
			return nil, fmt.Errorf("invalid uncertainty deferral %q", name)
		}
		if reason != "Not exported. The Go form comes with its own task." {
			return nil, fmt.Errorf("invalid uncertainty deferral reason for %q", name)
		}
		deferred[name] = true
	}
	return deferred, nil
}

// Given invalid deferrals, when coverage reads the table, then each is rejected.
func TestUncertaintyDeferralsAreStrict(t *testing.T) {
	row := func(name, reason string) string { return "| `" + name + "` | " + reason + " |\n" }
	reason := "Not exported. The Go form comes with its own task."
	valid := row("legendre_value_u", reason)
	rustNames := map[string]bool{"legendre_value_u": true, "synthesis_u": true, "legendre_value": true, "missing_u": true}
	goFunctions := map[string]any{"legendre_value": LegendreValue[float64], "synthesis": Synthesis[float64], "synthesis_u": SynthesisU[float64]}
	deferred, err := uncertaintyDeferrals(uncertaintyDeferralsHeading+valid, rustNames, goFunctions)
	if err != nil || len(deferred) != 1 || !deferred["legendre_value_u"] {
		t.Fatalf("valid deferral: %v, %v", deferred, err)
	}
	for _, invalid := range []string{
		row("legendre_value", reason), row("synthesis_u", reason),
		row("unknown_u", reason), row("missing_u", reason),
		row("legendre_value_u", "No reason."), valid + valid,
	} {
		t.Run(invalid, func(t *testing.T) {
			if _, err := uncertaintyDeferrals(uncertaintyDeferralsHeading+invalid, rustNames, goFunctions); err == nil {
				t.Fatal("invalid deferral accepted")
			}
		})
	}
}
