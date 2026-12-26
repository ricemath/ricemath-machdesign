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

// TestCoverageOfHeader reads the C header and the Rust modules. For each module
// that has a Go file go/<module>.go, each function of the header that belongs to
// the module (also its _u and _propagate forms) must exist in Go. A module with no
// Go file is named in the log as open.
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
	var open []string
	found := 0
	for _, src := range srcs {
		mod := strings.TrimSuffix(filepath.Base(src), ".rs")
		text, err := os.ReadFile(src)
		if err != nil {
			t.Fatal(err)
		}
		fns := map[string]bool{}
		for _, m := range pubFn.FindAllStringSubmatch(string(text), -1) {
			fns[m[1]] = true
		}
		if len(fns) == 0 {
			continue
		}
		_, goErr := os.Stat(fixture.Path("go", mod+".go"))
		ported := goErr == nil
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
			if ported && !have[pascal(base)+suffix] {
				t.Errorf("module %s: Go function %s is missing for rm_machdesign_%s", mod, pascal(base)+suffix, n)
			}
		}
		if count > 0 && ported {
			found += count
		} else if count > 0 {
			open = append(open, mod)
		}
	}
	if found == 0 {
		t.Fatal("no function of the header was matched with a ported module")
	}
	sort.Strings(open)
	t.Logf("modules not ported yet: %s", strings.Join(open, ", "))
}
