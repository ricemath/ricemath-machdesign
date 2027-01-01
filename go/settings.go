package machdesign

import (
	"fmt"
	"hash/fnv"
	"math"
	"strconv"
	"strings"
)

// SettingInfo describes one field, in specification order.
type SettingInfo struct {
	Key, Unit, Citation, Locator string
	Exact                        bool
	Text                         string
}

// ConfigError identifies a config fault. Line is one-based (zero for setters);
// Start and End delimit the offending UTF-8 bytes in the supplied text.
type ConfigError struct {
	Kind             string
	Line, Start, End int
}

func (e *ConfigError) Error() string { return fmt.Sprintf("line %d: %s", e.Line, e.Kind) }

func configError(kind string) error { return &ConfigError{Kind: kind} }

type settingCoefficient struct {
	key, citation string
	negative      bool
}

// Get reads a numeric key; a key ending in _sd reads its standard deviation.
func (s Settings) Get(key string) (Measured, error) {
	base := strings.TrimSuffix(key, "_sd")
	m := s.numeric(base)
	if m == nil {
		return Measured{}, configError("UnknownKey")
	}
	if base != key {
		return Exact(m.stdDev), nil
	}
	return *m, nil
}

// Set changes a numeric field atomically. Use Exact(value) for zero uncertainty.
func (s *Settings) Set(key string, value Measured) error {
	work := *s
	base := strings.TrimSuffix(key, "_sd")
	m := work.numeric(base)
	if m == nil {
		return configError("UnknownKey")
	}
	if base != key {
		m.stdDev = value.value
	} else {
		*m = value
	}
	if math.IsNaN(m.value) || math.IsInf(m.value, 0) || math.IsNaN(m.stdDev) || math.IsInf(m.stdDev, 0) {
		return configError("BadNumber")
	}
	if m.stdDev < 0 {
		return configError("NegativeStdDev")
	}
	if err := work.Validate(); err != nil {
		return configError("OutOfRange")
	}
	*s = work
	return nil
}

// SetFraction sets an exact p/q; q must be positive and both integers at most 2^53 in magnitude.
func (s *Settings) SetFraction(key string, p, q int64) error {
	if q < 1 || q > 1<<53 || p < -(1<<53) || p > 1<<53 {
		return configError("BadNumber")
	}
	return s.Set(key, Exact(float64(p)/float64(q)))
}

// SetNamed selects a set of the requested field, resetting its coefficients.
func (s *Settings) SetNamed(key, name string) error {
	work := *s
	field := work.named(key)
	defaults := DefaultSettings()
	expected := defaults.named(key)
	if field == nil || expected == nil || name != *expected {
		return configError("UnknownSet")
	}
	*field = name
	for _, c := range settingCoefficients {
		if strings.HasPrefix(c.key, key+".") {
			*work.numeric(c.key) = *defaults.numeric(c.key)
		}
	}
	*s = work
	return nil
}

func (s Settings) validateCoefficients() error {
	defaults := DefaultSettings()
	for _, info := range DescribeSettings() {
		if field := s.named(info.Key); field != nil && *field != *defaults.named(info.Key) {
			return &Error{Kind: KindBadSetting, Argument: info.Key}
		}
	}
	for _, c := range settingCoefficients {
		if !strings.Contains(c.key, ".") {
			continue
		}
		m := s.numeric(c.key)
		if math.IsNaN(m.value) || math.IsInf(m.value, 0) || math.IsNaN(m.stdDev) || math.IsInf(m.stdDev, 0) || m.stdDev < 0 || (c.negative && m.value > 0) || (!c.negative && m.value <= 0) {
			return &Error{Kind: KindBadSetting, Argument: c.key}
		}
	}
	return nil
}

func configNumber(text string) (float64, error) {
	bad := configError("BadNumber")
	if strings.Contains(text, "/") {
		parts := strings.Split(text, "/")
		if len(parts) != 2 {
			return 0, bad
		}
		for i, part := range parts {
			digits := part
			if i == 0 {
				digits = strings.TrimPrefix(strings.TrimPrefix(digits, "+"), "-")
			}
			if digits == "" || strings.Trim(digits, "0123456789") != "" {
				return 0, bad
			}
		}
		p, e1 := strconv.ParseInt(parts[0], 10, 64)
		q, e2 := strconv.ParseInt(parts[1], 10, 64)
		if e1 != nil || e2 != nil || q < 1 || q > 1<<53 || p < -(1<<53) || p > 1<<53 {
			return 0, bad
		}
		return float64(p) / float64(q), nil
	}
	n, err := strconv.ParseFloat(text, 64)
	if err != nil || math.IsNaN(n) || math.IsInf(n, 0) || strings.ContainsAny(text, "xXpP_") {
		return 0, bad
	}
	return n, nil
}

func configValue(text string) (string, error) {
	if text == "" {
		return "", configError("BadNumber")
	}
	if strings.ContainsAny(text[:1], "[{&*!|>") {
		return "", configError("NotSupported")
	}
	if text[0] == '\'' || text[0] == '"' {
		if len(text) < 2 || text[len(text)-1] != text[0] {
			return "", configError("BadSyntax")
		}
		text = text[1 : len(text)-1]
	}
	return text, nil
}

func yamlComment(text string) string {
	var quote byte
	for i := 0; i < len(text); i++ {
		c := text[i]
		if quote != 0 {
			if c == quote {
				quote = 0
			}
			continue
		}
		if (c == '\'' || c == '"') && (i == 0 || text[i-1] == ' ' || text[i-1] == ':') {
			quote = c
		}
		if c == '#' && (i == 0 || text[i-1] == ' ') {
			return strings.TrimRight(text[:i], " ")
		}
	}
	return strings.TrimRight(text, " ")
}

type configLeaf struct {
	key, value                             string
	line, start, end, valueStart, valueEnd int
}

func (l configLeaf) fault(kind string, value bool) error {
	start, end := l.start, l.end
	if value {
		start, end = l.valueStart, l.valueEnd
	}
	return &ConfigError{kind, l.line, start, end}
}

// ApplyYaml applies the machdesign section transactionally and returns its leaf count.
// It accepts the subset of YAML described in spec/settings.md, including exact fractions.
func (s *Settings) ApplyYaml(text string) (int, error) {
	leaves, err := yamlLeaves(text)
	if err != nil {
		return 0, err
	}
	work := *s
	seen := map[string]bool{}
	for phase := 0; phase < 3; phase++ {
		for _, l := range leaves {
			key := strings.TrimSuffix(l.key, ".set")
			named := work.named(key) != nil
			base := strings.TrimSuffix(key, "_sd")
			if phase == 0 {
				if !named && work.numeric(base) == nil {
					return 0, l.fault("UnknownKey", false)
				}
				if seen[key] {
					return 0, l.fault("DuplicateKey", false)
				}
				seen[key] = true
			}
			if (phase == 0 && !named) || (phase == 1 && (named || base != key)) || (phase == 2 && (named || base == key)) {
				continue
			}
			value, err := configValue(l.value)
			if err == nil {
				if named {
					err = work.SetNamed(key, value)
				} else {
					var n float64
					n, err = configNumber(value)
					if err == nil {
						err = work.Set(key, Exact(n))
					}
				}
			}
			if err != nil {
				e := err.(*ConfigError)
				return 0, l.fault(e.Kind, true)
			}
		}
	}
	*s = work
	return len(leaves), nil
}

func yamlLeaves(text string) ([]configLeaf, error) {
	var leaves []configLeaf
	inSection, seen, doc, contentSeen := false, false, false, false
	level1, level2, offset := 0, 0, 0
	parent := ""
	var pending *configLeaf
	for i, raw := range strings.SplitAfter(text, "\n") {
		start := offset
		offset += len(raw)
		raw = strings.TrimSuffix(strings.TrimSuffix(raw, "\n"), "\r")
		indent := len(raw) - len(strings.TrimLeft(raw, " "))
		content := yamlComment(raw[indent:])
		if strings.TrimSpace(content) == "" {
			continue
		}
		whole := configLeaf{line: i + 1, start: start + indent, end: start + indent + len(content)}
		if content[0] == '\t' {
			if inSection {
				whole.end = whole.start + 1
				return nil, whole.fault("BadSyntax", false)
			}
			continue
		}
		if indent == 0 && content == "---" {
			if doc || contentSeen {
				return nil, whole.fault("BadSyntax", false)
			}
			doc = true
			continue
		}
		contentSeen = true
		if indent > 0 && !inSection {
			continue
		}
		if content == "-" || strings.HasPrefix(content, "- ") {
			if inSection {
				return nil, whole.fault("NotSupported", false)
			}
			continue
		}
		colon := -1
		for j := 0; j < len(content); j++ {
			if content[j] == ':' && (j+1 == len(content) || content[j+1] == ' ') {
				colon = j
				break
			}
		}
		if colon < 0 {
			return nil, whole.fault("BadSyntax", false)
		}
		key := strings.TrimRight(content[:colon], " ")
		rest := strings.TrimLeft(content[colon+1:], " ")
		whole.key, whole.value = key, rest
		whole.end = whole.start + len(key)
		whole.valueStart, whole.valueEnd = start+indent+len(content)-len(rest), start+indent+len(content)
		if indent == 0 {
			if pending != nil {
				return nil, pending.fault("BadSyntax", false)
			}
			parent, level1, level2 = "", 0, 0
			inSection = key == "machdesign"
			if inSection {
				if seen {
					return nil, whole.fault("DuplicateSection", false)
				}
				seen = true
				if rest != "" {
					kind := "BadSyntax"
					if strings.ContainsAny(rest[:1], "[{") {
						kind = "NotSupported"
					}
					return nil, whole.fault(kind, true)
				}
			}
			continue
		}
		if level1 == 0 {
			level1 = indent
		}
		if indent < level1 {
			return nil, whole.fault("BadSyntax", false)
		}
		if indent == level1 {
			if pending != nil {
				return nil, pending.fault("BadSyntax", false)
			}
			parent, level2 = "", 0
			if rest == "" {
				defaults := DefaultSettings()
				if defaults.named(key) != nil {
					parent = key
					p := whole
					pending = &p
					continue
				}
			}
		} else {
			if parent == "" {
				return nil, whole.fault("BadSyntax", false)
			}
			if level2 == 0 {
				level2 = indent
			}
			if indent > level2 {
				return nil, whole.fault("TooDeep", false)
			}
			if indent < level2 {
				return nil, whole.fault("BadSyntax", false)
			}
			if pending != nil && pending.key != parent {
				return nil, pending.fault("BadSyntax", false)
			}
			pending = nil
			if rest == "" {
				p := whole
				pending = &p
				continue
			}
			whole.key = parent + "." + key
		}
		leaves = append(leaves, whole)
	}
	if pending != nil {
		return nil, pending.fault("BadSyntax", false)
	}
	return leaves, nil
}

func yamlNumber(v, sd float64) string {
	shortest := strconv.FormatFloat(v, 'e', -1, 64)
	significant := strings.Split(shortest, "e")[0]
	significant = strings.NewReplacer(".", "", "-", "").Replace(significant)
	if sd == 0 && math.Trunc(v) != v && len(significant) > 15 {
		for q := int64(1); q <= 100000; q++ {
			p := math.Round(v * float64(q))
			if math.Abs(p) > 9e15 {
				break
			}
			if p != 0 && p/float64(q) == v {
				return fmt.Sprintf("%.0f/%d", p, q)
			}
		}
	}
	return strconv.FormatFloat(v, 'f', -1, 64)
}

// Yaml writes all settings in specification order, with the core's citations and exact fractions.
func (s Settings) Yaml() string {
	var out strings.Builder
	out.WriteString("machdesign:\n")
	for _, info := range DescribeSettings() {
		field := s.named(info.Key)
		indent := "  "
		if field != nil {
			fmt.Fprintf(&out, "  %s:   # %s\n    set: %s   # %s\n", info.Key, *field, *field, *field)
			indent = "    "
		}
		for _, c := range settingCoefficients {
			name := c.key
			if field != nil {
				if !strings.HasPrefix(name, info.Key+".") {
					continue
				}
				name = strings.TrimPrefix(name, info.Key+".")
			} else if name != info.Key {
				continue
			}
			m := s.numeric(c.key)
			fmt.Fprintf(&out, "%s%s: %s   # %s\n", indent, name, yamlNumber(m.value, m.stdDev), c.citation)
			if m.stdDev != 0 {
				fmt.Fprintf(&out, "%s%s_sd: %s   # %s\n", indent, name, yamlNumber(m.stdDev, 1), c.citation)
			}
		}
	}
	return out.String()
}

// Fingerprint is FNV-1a (64 bit) of Yaml, an identifier for reproducibility.
func (s Settings) Fingerprint() uint64 {
	h := fnv.New64a()
	_, _ = h.Write([]byte(s.Yaml()))
	return h.Sum64()
}
