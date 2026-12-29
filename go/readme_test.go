package machdesign

import (
	"os"
	"os/exec"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

func block(t *testing.T, text, open string) string {
	t.Helper()
	i := strings.Index(text, open)
	if i < 0 {
		t.Fatalf("README has no block %q", open)
	}
	rest := text[i+len(open):]
	j := strings.Index(rest, "```")
	if j < 0 {
		t.Fatal("block is not closed")
	}
	return rest[:j]
}

// TestReadmeExample checks that the example of the user page is the file
// examples/readme/main.go and that its output is the output on the page.
func TestReadmeExample(t *testing.T) {
	page, err := os.ReadFile(fixture.Path("go", "README.md"))
	if err != nil {
		t.Fatal(err)
	}
	text := string(page)
	if !strings.Contains(text, "<!-- user-page -->") {
		t.Error("the mark of the user page is missing")
	}
	src, err := os.ReadFile(fixture.Path("go", "examples", "readme", "main.go"))
	if err != nil {
		t.Fatal(err)
	}
	if block(t, text, "```go\n") != string(src) {
		t.Error("the example on the page differs from examples/readme/main.go")
	}
	cmd := exec.Command("go", "run", "./examples/readme")
	cmd.Dir = fixture.Path("go")
	got, err := cmd.Output()
	if err != nil {
		t.Fatal(err)
	}
	if want := block(t, text, "Output:\n\n```text\n"); string(got) != want {
		t.Errorf("output differs:\n%s\nvs\n%s", got, want)
	}
}

// Given the Go user page, when the batch table is read, then it names every batch call.
func TestBatchReadme(t *testing.T) {
	page, err := os.ReadFile(fixture.Path("go", "README.md"))
	if err != nil {
		t.Fatal(err)
	}
	text := string(page)
	for _, name := range []string{
		"OctahedralShearStressBatch", "TrescaStressBatch", "HelicalSpringStressBatch",
		"HelicalSpringRateBatch", "BoltTorqueBatch", "GearToothBendingStressBatch",
		"EnduranceLimitEstimateBatch",
	} {
		if !strings.Contains(text, "| `"+name+"(") {
			t.Errorf("batch table is missing %s", name)
		}
	}
	for _, stale := range []string{"Not in Go: use a loop", "array calls (`_batch`) are not in Go"} {
		if strings.Contains(text, stale) {
			t.Errorf("outdated batch documentation: %s", stale)
		}
	}
}
