package sht

import (
	"bytes"
	"os"
	"testing"
)

// TestNoticeCopyMatchesRoot checks that go/NOTICE is the same text as the root NOTICE.
func TestNoticeCopyMatchesRoot(t *testing.T) {
	root, err := os.ReadFile("../NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	copied, err := os.ReadFile("NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(root, copied) {
		t.Fatal("go/NOTICE differs from the root NOTICE; copy it again")
	}
}
