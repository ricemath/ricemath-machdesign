// Package fixture reads the reference data of the repository in place (no copy).
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"runtime"
	"strconv"
	"strings"
)

// Row is one reference row: name, inputs, result and gradient.
type Row struct {
	Name   string
	Inputs []float64
	Result float64
	Grad   []float64
}

// Root gives the folder of the repository (the parent of go/).
func Root() string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Join(filepath.Dir(file), "..", "..", "..")
}

// Path gives a path under the repository folder.
func Path(parts ...string) string { return filepath.Join(append([]string{Root()}, parts...)...) }

var indexSuffix = regexp.MustCompile(`[0-9]+$`)

func floats(s string) ([]float64, error) {
	var out []float64
	for _, f := range strings.Split(s, ",") {
		if f == "" {
			continue
		}
		x, err := strconv.ParseFloat(f, 64)
		if err != nil {
			return nil, err
		}
		out = append(out, x)
	}
	return out, nil
}

// Load reads a file of tests/data. The row name has the index at its end removed.
func Load(name string) ([]Row, error) {
	f, err := os.Open(Path("tests", "data", name))
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }()
	var rows []Row
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	for sc.Scan() {
		cols := strings.Split(sc.Text(), "\t")
		if len(cols) != 4 {
			continue
		}
		r := Row{Name: indexSuffix.ReplaceAllString(cols[0], "")}
		if r.Inputs, err = floats(cols[1]); err != nil {
			return nil, fmt.Errorf("%s: %w", cols[0], err)
		}
		if r.Result, err = strconv.ParseFloat(cols[2], 64); err != nil {
			return nil, fmt.Errorf("%s: %w", cols[0], err)
		}
		if r.Grad, err = floats(cols[3]); err != nil {
			return nil, fmt.Errorf("%s: %w", cols[0], err)
		}
		rows = append(rows, r)
	}
	return rows, sc.Err()
}
