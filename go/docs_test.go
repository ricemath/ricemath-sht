package sht

import (
	"os"
	"strings"
	"testing"
)

const outputMarker = "<!-- expected output of go/example_test.go -->"

// fencedBlocks gives the text of each fenced block with the given language.
func fencedBlocks(document, language string) []string {
	var blocks []string
	var current []string
	inside := false
	for line := range strings.SplitSeq(document, "\n") {
		switch {
		case !inside && strings.TrimSpace(line) == "```"+language:
			inside, current = true, make([]string, 0, 16)
		case inside && strings.TrimSpace(line) == "```":
			inside = false
			blocks = append(blocks, strings.Join(current, "\n"))
		case inside:
			current = append(current, line)
		}
	}
	return blocks
}

// markedParts gives the code between each docs:start and docs:end of the example file, with the
// indentation removed, and the lines of each Output comment that follows it.
func markedParts(t *testing.T, source string) (code, output []string) {
	t.Helper()
	var part, out []string
	mode := ""
	for line := range strings.SplitSeq(source, "\n") {
		trimmed := strings.TrimSpace(line)
		switch {
		case trimmed == "// docs:start":
			mode, part, out = "code", make([]string, 0, 16), make([]string, 0, 16)
		case mode == "code" && trimmed == "// docs:end":
			code = append(code, strings.Join(part, "\n"))
			mode = "gap"
		case mode == "code":
			part = append(part, strings.TrimPrefix(line, "\t"))
		case mode == "gap" && trimmed == "// Output:":
			mode = "output"
		case mode == "output" && strings.HasPrefix(trimmed, "//"):
			out = append(out, strings.TrimPrefix(strings.TrimPrefix(trimmed, "//"), " "))
		case mode == "output":
			output = append(output, out...)
			mode = ""
		}
	}
	if len(code) == 0 {
		t.Fatal("no docs:start part in example_test.go")
	}
	return code, output
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	document, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	text := string(document)
	code, output := markedParts(t, string(source))
	blocks := fencedBlocks(text, "go")
	for _, part := range code {
		found := false
		for _, block := range blocks {
			if strings.TrimSpace(block) == strings.TrimSpace(part) {
				found = true
			}
		}
		if !found {
			t.Errorf("no go block of docs/go.md holds the marked code:\n%s", part)
		}
	}
	index := strings.Index(text, outputMarker)
	if index < 0 {
		t.Fatalf("docs/go.md has no line %q", outputMarker)
	}
	texts := fencedBlocks(text[index:], "text")
	if len(texts) == 0 {
		t.Fatal("no text block after the marker line")
	}
	have := strings.Split(strings.TrimSpace(texts[0]), "\n")
	if len(have) != len(output) {
		t.Fatalf("the text block has %d lines, the examples print %d", len(have), len(output))
	}
	for i := range output {
		if have[i] != output[i] {
			t.Errorf("output line %d: docs/go.md has %q, example_test.go has %q", i+1, have[i], output[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	document, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	names := map[string]string{
		"legendre_column": "LegendreColumn", "legendre_value": "LegendreValue",
		"gauss_legendre_rings": "GaussLegendreRings", "ring_weights": "RingWeights",
		"polar": "NewPolar", "coefficient_index": "CoefficientIndex",
		"synthesis": "Synthesis", "analysis": "Analysis", "synthesis_at": "SynthesisAt",
		"synthesis_u": "SynthesisU", "analysis_u": "AnalysisU", "wigner_d": "WignerD",
		"rotate": "Rotate", "rotate_u": "RotateU", "power_spectrum": "PowerSpectrum",
		"power_spectrum_u": "PowerSpectrumU", "spin_column": "SpinColumn", "spin_value": "SpinValue",
		"equal_area_rings": "EqualAreaRings", "equal_area_pixels": "EqualAreaPixels",
		"spin_scratch_len": "SpinScratchLen", "spin_coefficient_index": "SpinCoefficientIndex",
		"spin_synthesis": "SpinSynthesis", "spin_analysis": "SpinAnalysis",
		"spin_analysis_refined": "SpinAnalysisRefined", "spin_synthesis_u": "SpinSynthesisU",
		"spin_analysis_u": "SpinAnalysisU",
	}
	if len(names) != 27 {
		t.Fatalf("the map has %d names, want 27", len(names))
	}
	for rust, goName := range names {
		if !strings.Contains(string(document), "### `"+goName+"`") {
			t.Errorf("docs/go.md has no section for %s (%s)", goName, rust)
		}
	}
}

func TestDocsGoNamesTheVectorMaskedAndWignerFunctions(t *testing.T) {
	document, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{
		"Wigner3j", "Wigner3jRange", "Wigner3jAll", "ClebschGordan", "Gaunt", "MaskCoupling",
		"BinMatrix", "BinSpectrum", "DecoupleWorkLen", "Decouple", "DecoupleU", "ApodisedCap",
		"ApodisedCapWorkLen", "ApodisedCapSpectrum", "VectorWorkLen", "VectorSynthesis",
		"GradientField", "VectorAnalysis", "Divergence", "VerticalCurl", "Laplacian",
		"InverseLaplacian", "GaussianSmooth", "LaplacianU", "InverseLaplacianU", "GaussianSmoothU",
	} {
		if !strings.Contains(string(document), "### `"+name+"`") {
			t.Errorf("docs/go.md has no section for %s", name)
		}
	}
}
