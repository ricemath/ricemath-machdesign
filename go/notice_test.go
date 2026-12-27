package machdesign

import (
	"bytes"
	"os"
	"testing"
)

// Given the NOTICE of the repository root and the copy in go/, when they are read, then they are equal.
func TestNoticeCopyEqualsRootNotice(t *testing.T) {
	root, err := os.ReadFile("../NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	copied, err := os.ReadFile("NOTICE")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(root, copied) {
		t.Fatal("go/NOTICE differs from NOTICE; copy the root file over it")
	}
}
