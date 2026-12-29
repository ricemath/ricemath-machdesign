package machdesign

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

func pascal(name string) string {
	var b strings.Builder
	for _, p := range strings.Split(name, "_") {
		if p == "" {
			continue
		}
		if strings.Trim(p[:len(p)-1], "0123456789") == "" && p[len(p)-1] == 'd' {
			p = strings.ToUpper(p) // a name part such as 2d or 3d gives 2D or 3D
		}
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

func goFunctions(t *testing.T) map[string]bool {
	t.Helper()
	files, err := filepath.Glob(fixture.Path("go", "*.go"))
	if err != nil {
		t.Fatal(err)
	}
	out := map[string]bool{}
	for _, f := range files {
		if strings.HasSuffix(f, "_test.go") {
			continue
		}
		tree, err := parser.ParseFile(token.NewFileSet(), f, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, d := range tree.Decls {
			if fn, ok := d.(*ast.FuncDecl); ok && fn.Recv == nil && fn.Name.IsExported() {
				out[fn.Name.Name] = true
			}
		}
	}
	return out
}

// openModules is the one list of the modules of src/ that are not ported yet.
// A module leaves this list when its last function is ported; the test fails
// when a complete module stays on the list.
var openModules = map[string]bool{}

// TestCoverageOfHeader reads the C header and the Rust modules. Each function of
// the header that belongs to a module (also its _u and _propagate forms) must
// exist in Go, unless the module is on the list openModules. A module on the
// list that has no missing function fails too.
func TestCoverageOfHeader(t *testing.T) {
	head, err := os.ReadFile(fixture.Path("capi", "include", "ricemath_machdesign.h"))
	if err != nil {
		t.Fatal(err)
	}
	decl := regexp.MustCompile(`int32_t rm_machdesign_([a-z0-9_]+)\(`)
	var names []string
	for _, m := range decl.FindAllStringSubmatch(string(head), -1) {
		names = append(names, m[1])
	}
	if len(names) == 0 {
		t.Fatal("no function names found in the C header")
	}
	srcs, err := filepath.Glob(fixture.Path("src", "*.rs"))
	if err != nil || len(srcs) == 0 {
		t.Fatalf("no Rust modules found: %v", err)
	}
	pubFn := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	have := goFunctions(t)
	seen := map[string]bool{}
	var open []string
	for _, src := range srcs {
		mod := strings.TrimSuffix(filepath.Base(src), ".rs")
		text, err := os.ReadFile(src)
		if err != nil {
			t.Fatal(err)
		}
		fns := map[string]bool{}
		for _, m := range pubFn.FindAllStringSubmatch(string(text), -1) {
			if m[1] == "batch_kernel" {
				continue // Rust kernel diagnostic; it has no C or Go numerical call.
			}
			fns[m[1]] = true
		}
		var missing []string
		count := 0
		for _, n := range names {
			base, suffix := n, ""
			switch {
			case strings.HasSuffix(n, "_propagate"):
				base, suffix = strings.TrimSuffix(n, "_propagate"), "Propagate"
			case strings.HasSuffix(n, "_u"):
				base, suffix = strings.TrimSuffix(n, "_u"), "U"
			}
			if !fns[base] {
				continue
			}
			count++
			if !have[pascal(base)+suffix] {
				missing = append(missing, pascal(base)+suffix)
			}
		}
		if count == 0 {
			continue
		}
		seen[mod] = true
		switch {
		case openModules[mod] && len(missing) == 0:
			t.Errorf("module %s is complete: remove it from openModules", mod)
		case openModules[mod]:
			open = append(open, mod)
		default:
			for _, m := range missing {
				t.Errorf("module %s: Go function %s is missing", mod, m)
			}
		}
	}
	for mod := range openModules {
		if !seen[mod] {
			t.Errorf("module %s of openModules has no function in the C header", mod)
		}
	}
	sort.Strings(open)
	t.Logf("modules not ported yet: %s", strings.Join(open, ", "))
}
