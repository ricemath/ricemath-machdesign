package machdesign

import (
	"errors"
	"os"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-machdesign/go/internal/fixture"
)

// Given the shared YAML cases, applying each case reproduces its result and rolls back on error.
func TestSettingsConfigReplay(t *testing.T) {
	lines, err := fixture.Lines("spec", "config_cases.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, line := range lines {
		if strings.HasPrefix(line, "#") || line == "" {
			continue
		}
		c := strings.Split(line, "\t")
		if c[1] != "yaml" {
			continue
		}
		t.Run(c[0], func(t *testing.T) {
			s := DefaultSettings()
			before := s
			text := strings.NewReplacer(`\n`, "\n", `\r`, "\r", `\t`, "\t").Replace(c[2])
			n, err := s.ApplyYaml(text)
			want := strings.Fields(c[3])
			if want[0] == "ok" {
				count, _ := strconv.Atoi(want[1])
				if err != nil || n != count {
					t.Fatalf("count %d, error %v; want %s", n, err, c[3])
				}
				restored := DefaultSettings()
				if _, err := restored.ApplyYaml(s.Yaml()); err != nil || restored != s {
					t.Fatalf("case round trip: %v", err)
				}
			} else {
				var e *ConfigError
				no, _ := strconv.Atoi(want[2])
				if !errors.As(err, &e) || e.Kind != want[1] || e.Line != no {
					t.Fatalf("error %v; want %s", err, c[3])
				}
				if s != before || n != 0 {
					t.Fatal("error changed settings or returned an applied count")
				}
			}
			for _, check := range strings.Split(c[4], ";") {
				if check == "" {
					continue
				}
				pair := strings.SplitN(check, "=", 2)
				v := strings.Fields(pair[1])
				value, _ := strconv.ParseFloat(v[0], 64)
				sd, _ := strconv.ParseFloat(v[1], 64)
				got, err := s.Get(pair[0])
				if err != nil || got != (Measured{value, sd}) {
					t.Fatalf("%s: %v %v", pair[0], got, err)
				}
			}
		})
	}
}

// Given the generated schema, metadata, defaults and named selections replay every field.
func TestSettingsMetadataAndAccess(t *testing.T) {
	info := DescribeSettings()
	lines, err := fixture.Lines("spec", "settings.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if len(info) != len(lines)-1 {
		t.Fatal("metadata count")
	}
	s := DefaultSettings()
	if err := s.Validate(); err != nil {
		t.Fatal(err)
	}
	for i, line := range lines[1:] {
		c := strings.Split(line, "\t")
		if info[i].Key != c[0] || info[i].Citation != c[7] || info[i].Text != c[9] {
			t.Fatalf("metadata: %s", c[0])
		}
		if c[1] == "set" {
			if err := s.SetNamed(c[0], c[2]); err != nil {
				t.Fatal(err)
			}
		} else {
			value, _ := strconv.ParseFloat(c[2], 64)
			sd, _ := strconv.ParseFloat(c[3], 64)
			got, err := s.Get(c[0])
			if err != nil || got != (Measured{value, sd}) {
				t.Fatalf("default: %s", c[0])
			}
			if err := s.Set(c[0], got); err != nil {
				t.Fatal(err)
			}
		}
	}
	copyInfo := DescribeSettings()
	copyInfo[0].Key = "changed"
	if reflect.DeepEqual(copyInfo, DescribeSettings()) {
		t.Fatal("metadata aliases package state")
	}
	before := s
	for _, f := range []func() error{
		func() error { return s.SetFraction("bearing_exponent_ball", 1, 0) },
		func() error { return s.SetNamed("constants", s.SizeFactor) },
		func() error { return s.Set("missing", Exact(1)) },
		func() error { return s.Set("bearing_exponent_ball", Exact(-1)) },
	} {
		if f() == nil || s != before {
			t.Fatal("invalid setter changed settings")
		}
	}
	if _, err := s.Get("missing"); err == nil {
		t.Fatal("unknown getter")
	}
	if err := s.SetFraction("bearing_exponent_roller", 10, 3); err != nil {
		t.Fatal(err)
	}
	if s != before {
		t.Fatal("fraction differs from default")
	}
}

// Given settings from each successful YAML case, serialization round trips without changing its fingerprint.
func TestSettingsYamlFingerprint(t *testing.T) {
	s := DefaultSettings()
	text := s.Yaml()
	restored := DefaultSettings()
	if _, err := restored.ApplyYaml(text); err != nil || restored != s {
		t.Fatalf("round trip: %v", err)
	}
	if want, ok := os.LookupEnv("RM_GO_SETTINGS_YAML"); ok && text != want {
		t.Fatalf("YAML differs from Rust:\n%s", text)
	}
	if want, ok := os.LookupEnv("RM_GO_SETTINGS_FINGERPRINT"); ok && strconv.FormatUint(s.Fingerprint(), 10) != want {
		t.Fatal("fingerprint differs from Rust")
	}
	if restored.Fingerprint() != s.Fingerprint() {
		t.Fatal("fingerprint changed")
	}
	if err := restored.SetFraction("constants.gravitational_constant", 1, 3); err != nil {
		t.Fatal(err)
	}
	if restored.Fingerprint() == s.Fingerprint() {
		t.Fatal("fingerprint ignored a change")
	}
	again := DefaultSettings()
	if _, err := again.ApplyYaml(restored.Yaml()); err != nil || again != restored {
		t.Fatalf("fraction round trip: %v", err)
	}
}

// Given the existing endurance oracle, changing a coefficient affects calculation and named selection resets it.
func TestSettingsCoefficientReplay(t *testing.T) {
	lines, err := fixture.Lines("spec", "constants.tsv")
	if err != nil {
		t.Fatal(err)
	}
	defaults := DefaultSettings()
	for _, line := range lines[1:] {
		c := strings.Split(line, "\t")
		value, _ := strconv.ParseFloat(c[2], 64)
		sd, _ := strconv.ParseFloat(c[3], 64)
		s := defaults
		key := "constants." + c[1]
		got, err := s.Get(key)
		if err != nil || got != (Measured{value, sd}) {
			t.Fatalf("constant %s: %v %v", key, got, err)
		}
		if err := s.Set(key, Exact(value*2)); err != nil {
			t.Fatal(err)
		}
		if err := s.SetNamed("constants", c[0]); err != nil || s != defaults {
			t.Fatalf("reset %s: %v", key, err)
		}
	}
	for _, row := range fatigueRows(t, "fatigue.tsv", "endurance_limit_estimate") {
		s := defaults
		original, err := s.Get("endurance_limit.ratio")
		if err != nil {
			t.Fatal(err)
		}
		if err := s.Set("endurance_limit.ratio", Exact(original.value*2)); err != nil {
			t.Fatal(err)
		}
		before, err := EnduranceLimitEstimateWith(defaults, row.X[0])
		if err != nil {
			t.Fatal(err)
		}
		after, err := EnduranceLimitEstimateWith(s, row.X[0])
		if err != nil {
			t.Fatal(err)
		}
		limit, _ := s.Get("endurance_limit.sut_limit")
		if row.X[0] <= limit.value {
			close(t, row.Name, after, before*2, tolRel)
		} else {
			close(t, row.Name, after, before, tolRel)
		}
		if err := s.SetNamed("endurance_limit", defaults.EnduranceLimit); err != nil || s != defaults {
			t.Fatalf("endurance reset: %v", err)
		}
	}
	invalid := defaults
	invalid.SizeFactor = "unknown"
	if invalid.Validate() == nil {
		t.Fatal("unknown set accepted")
	}
}
