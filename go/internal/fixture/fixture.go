// Package fixture reads the reference data of the repository in place
// (tests/data/*.tsv and spec/*.tsv). It copies nothing.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
)

// Row is one line of a reference file: a name, the inputs, the value and the gradient.
type Row struct {
	Name  string
	X     []float64
	Value float64
	Grad  []float64
}

// Root gives the root folder of the repository.
func Root() string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Clean(filepath.Join(filepath.Dir(file), "..", "..", ".."))
}

// Path gives the path of a file of the repository.
func Path(rel ...string) string {
	return filepath.Join(append([]string{Root()}, rel...)...)
}

func floats(s string) ([]float64, error) {
	if s == "" {
		return nil, nil
	}
	parts := strings.Split(s, ",")
	out := make([]float64, len(parts))
	for i, p := range parts {
		v, err := strconv.ParseFloat(strings.TrimSpace(p), 64)
		if err != nil {
			return nil, err
		}
		out[i] = v
	}
	return out, nil
}

// Lines reads the lines of a repository file.
func Lines(rel ...string) ([]string, error) {
	f, err := os.Open(Path(rel...))
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }()
	var out []string
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	for sc.Scan() {
		out = append(out, sc.Text())
	}
	return out, sc.Err()
}

// Rows reads tests/data/<file> and gives the rows whose name is
// <prefix> followed by digits only.
func Rows(file, prefix string) ([]Row, error) {
	lines, err := Lines("tests", "data", file)
	if err != nil {
		return nil, err
	}
	var rows []Row
	for _, l := range lines {
		c := strings.Split(l, "\t")
		if len(c) < 4 || !strings.HasPrefix(c[0], prefix) {
			continue
		}
		rest := strings.TrimPrefix(c[0], prefix)
		if rest == "" || strings.Trim(rest, "0123456789") != "" {
			continue
		}
		x, err := floats(c[1])
		if err != nil {
			return nil, fmt.Errorf("%s: %w", c[0], err)
		}
		v, err := strconv.ParseFloat(c[2], 64)
		if err != nil {
			return nil, fmt.Errorf("%s: %w", c[0], err)
		}
		g, err := floats(c[3])
		if err != nil {
			return nil, fmt.Errorf("%s: %w", c[0], err)
		}
		rows = append(rows, Row{Name: c[0], X: x, Value: v, Grad: g})
	}
	return rows, nil
}

// ListRow is one line of a reference file with a list of values: the inputs,
// the expected values and the expected gradient (empty when the file has "-").
type ListRow struct {
	Name string
	X, Y []float64
	Grad []float64
}

// ListRows reads tests/data/<file> and gives the rows whose name is
// <prefix> followed by digits only; the three data columns are lists ("-" is empty).
func ListRows(file, prefix string) ([]ListRow, error) {
	lines, err := Lines("tests", "data", file)
	if err != nil {
		return nil, err
	}
	list := func(s string) ([]float64, error) {
		if s == "-" {
			return nil, nil
		}
		return floats(s)
	}
	var rows []ListRow
	for _, l := range lines {
		c := strings.Split(l, "\t")
		if len(c) < 4 || !strings.HasPrefix(c[0], prefix) {
			continue
		}
		rest := strings.TrimPrefix(c[0], prefix)
		if rest == "" || strings.Trim(rest, "0123456789") != "" {
			continue
		}
		r := ListRow{Name: c[0]}
		for i, dst := range []*[]float64{&r.X, &r.Y, &r.Grad} {
			if *dst, err = list(c[i+1]); err != nil {
				return nil, fmt.Errorf("%s: %w", c[0], err)
			}
		}
		rows = append(rows, r)
	}
	return rows, nil
}
