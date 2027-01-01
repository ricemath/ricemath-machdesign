% Tests of the MATLAB package, run in GNU Octave from the repository root:
%   RICEMATH_MEX_DIR=<folder of the MEX file> octave-cli --no-gui matlab/tests/run_tests.m
% The reference data is read in place: tests/data/*.tsv and spec/config_cases.tsv. The list of functions is read
% from capi/include/ricemath_machdesign.h; the tests fail when the header has no function.
1;

function check(ok, varargin)
  global FAILS CHECKS
  CHECKS = CHECKS + 1;
  if ~ok
    FAILS = FAILS + 1;
    fprintf('FAIL %s\n', sprintf(varargin{:}));
  end
end

function lines = read_lines(path)
  fid = fopen(path, 'r');
  if fid < 0, error('test: cannot read %s', path); end
  text = fread(fid, Inf, 'uint8=>char')';
  fclose(fid);
  lines = strsplit(text, "\n");
end

function ident = caught(fn)
  ident = '';
  try
    fn();
  catch err
    ident = [err.identifier '|' err.message];
  end
end

function names = header_names(root)
  % The function names of the C header: plain forms only (no settings, _u, _propagate, _batch).
  text = fileread(fullfile(root, 'capi', 'include', 'ricemath_machdesign.h'));
  tok = regexp(text, 'int32_t rm_machdesign_(\w+)\(', 'tokens');
  all = cellfun(@(t) t{1}, tok, 'UniformOutput', false);
  keep = cellfun(@(n) isempty(regexp(n, '^settings|_u$|_propagate$|_batch$', 'once')), all);
  names = all(keep);
end

function test_coverage(root)
  names = header_names(root);
  check(~isempty(names), 'coverage: the header has no function');
  open = read_lines(fullfile(root, 'matlab', 'generated', 'open_forms.tsv'));
  open = open(2:end); open = open(~cellfun(@isempty, open));
  rows = read_lines(fullfile(root, 'matlab', 'generated', 'functions.tsv'));
  rows = rows(2:end); rows = rows(~cellfun(@isempty, rows));
  table = cellfun(@(r) strsplit(r, "\t"), rows, 'UniformOutput', false);
  tnames = cellfun(@(r) r{1}, table, 'UniformOutput', false);
  pkg = fullfile(root, 'matlab', '+ricemath', '+machdesign');
  header = fileread(fullfile(root, 'capi', 'include', 'ricemath_machdesign.h'));
  for i = 1:numel(names)
    n = names{i};
    if ~isempty(regexp(n, '_with$', 'once')) && any(strcmp(n(1:end-5), tnames)), continue; end
    has_m = exist(fullfile(pkg, [n '.m']), 'file') == 2;
    check(has_m || any(strcmp(n, open)), 'coverage: %s has no .m file and is not listed as open', n);
  end
  for i = 1:numel(tnames)
    n = tnames{i};
    check(exist(fullfile(pkg, [n '.m']), 'file') == 2, 'coverage: %s.m is missing', n);
    has_u = ~isempty(strfind(header, ['rm_machdesign_' n '_u(']));
    check(has_u == strcmp(table{i}{5}, '1'), 'coverage: %s: uncertain form in the header and the table differ', n);
    if has_u
      check(~isempty(strfind(header, ['rm_machdesign_' n '_propagate('])), 'coverage: %s has _u but no _propagate', n);
    end
  end
  check(numel(tnames) > 0, 'coverage: no function in matlab/generated/functions.tsv');
  check(isstruct(ricemath.machdesign.calibrations()), 'coverage: calibrations');
end

function test_replay(root)
  scalar_names = ricemath_machdesign_mex('info');
  aliases = struct('shaft_goodman', 'shaft_diameter_de_goodman', 'shaft_elliptic', 'shaft_diameter_de_elliptic', ...
    'shaft_safety_goodman', 'shaft_safety_factor_de_goodman', 'shaft_safety_elliptic', 'shaft_safety_factor_de_elliptic', ...
    'gear_bending', 'gear_tooth_bending_stress', 'gear_contact', 'gear_tooth_contact_stress', ...
    'elastic', 'elastic_coefficient', 'bearing_life', 'bearing_l10_life', 'bearing_hours', 'bearing_l10_hours', ...
    'bearing_load', 'bearing_equivalent_radial_load', 'spring_rate', 'helical_spring_rate', ...
    'spring_stress', 'helical_spring_stress', 'spring_stress_k', 'helical_spring_stress_k', ...
    'spring_direct_shear_factor', 'helical_spring_direct_shear_factor', 'intensity', 'mode_i_stress_intensity', ...
    'critical', 'critical_crack_length', 'neuber', 'notch_sensitivity_neuber', 'peterson', 'notch_sensitivity_peterson', ...
    'notch_factor', 'fatigue_notch_factor', 'c_si', 'paris_c_to_si', 'sines', 'sines_criterion', ...
    'crossland', 'crossland_criterion', 'rect_rn', 'neutral_radius_rectangle', 'circle_rn', 'neutral_radius_circle', ...
    'trap_rn', 'neutral_radius_trapezoid', 't_rn', 'neutral_radius_t_section', 'rect_e', 'curved_beam_eccentricity_rectangle', ...
    'circle_e', 'curved_beam_eccentricity_circle', 'screw_raise', 'power_screw_raise_torque', ...
    'screw_lower', 'power_screw_lower_torque', 'screw_eff', 'power_screw_efficiency', 'fit_p', 'interference_fit_pressure', ...
    'clutch_wear', 'clutch_torque_uniform_wear', 'clutch_pressure', 'clutch_torque_uniform_pressure');
  files = dir(fullfile(root, 'tests', 'data', '*.tsv'));
  count = 0;
  for f = 1:numel(files)
    lines = read_lines(fullfile(root, 'tests', 'data', files(f).name));
    for i = 1:numel(lines)
      cols = strsplit(lines{i}, "\t");
      if numel(cols) < 3 || any(cols{3} == ','), continue; end
      base = regexprep(cols{1}, '\d+$', '');
      if isfield(aliases, base), base = aliases.(base); end
      if exist(fullfile(root, 'matlab', '+ricemath', '+machdesign', [base '.m']), 'file') ~= 2, continue; end
      if ~any(strcmp(base, scalar_names)), continue; end
      [lead, ~, n_in, n_out] = ricemath_machdesign_mex('info', base);
      values = str2double(strsplit(cols{2}, ','));
      expected = str2double(cols{3});
      if ~isempty(lead) || numel(values) ~= n_in || any(isnan(values)) || n_out ~= 1, continue; end
      args = num2cell(values);
      got = ricemath.machdesign.(base)(args{:});
      count = count + 1;
      if isfinite(expected) && expected ~= 0
        check(abs(got - expected) / abs(expected) < 1e-9, 'replay %s: %.17g, expected %.17g', cols{1}, got, expected);
      else
        check(isequal(got, expected), 'replay %s: %.17g, expected %.17g', cols{1}, got, expected);
      end
    end
  end
  check(count > 60, 'replay: only %d reference rows matched', count);
end

function test_invalid_inputs(root)
  rows = read_lines(fullfile(root, 'matlab', 'generated', 'functions.tsv'));
  rows = rows(2:end); rows = rows(~cellfun(@isempty, rows));
  cal = fieldnames(ricemath.machdesign.calibrations());
  for i = 1:numel(rows)
    r = strsplit(rows{i}, "\t");
    name = r{1};
    [lead, ~, n_in] = ricemath_machdesign_mex('info', name);
    args = cell(1, numel(lead) + n_in);
    for k = 1:numel(lead)
      if lead(k) == 'k', args{k} = cal{1}; else args{k} = 0; end
    end
    for k = 1:n_in, args{numel(lead) + k} = NaN; end
    res = caught(@() ricemath.machdesign.(name)(args{:}));
    check(strncmp(res, 'ricemath:machdesign:', 20), 'invalid %s: no error with the right identifier (%s)', name, res);
    check(isempty(strfind(res, 'argument (none)')) && ~isempty(strfind(res, 'argument ')), 'invalid %s: the message does not name the argument (%s)', name, res);
  end
end

function test_arrays_and_uncertainty()

  t = ricemath.machdesign.bolt_torque(0.2, 0.01, [1000 2000; 3000 4000]);
  check(isequal(size(t), [2 2]) && abs(t(2, 1) - 6) < 1e-12, 'array: element by element');
  two = ricemath.machdesign.bolt_torque([0.2 0.2], [0.01 0.02], 1000);
  check(abs(two(2) - 4) < 1e-12, 'array: two arrays');
  res = caught(@() ricemath.machdesign.bolt_torque([0.2 0.2], [0.01 0.02 0.03], 1000));
  check(~isempty(strfind(res, 'ricemath:machdesign:length_mismatch')), 'array: different sizes (%s)', res);
  res = caught(@() ricemath.machdesign.bolt_torque(0.2, 0.01, [1000 -1]));
  check(~isempty(strfind(res, 'ricemath:machdesign:out_of_range')) && ~isempty(strfind(res, 'element 2')), 'array: bad element (%s)', res);
  [v, s, w] = ricemath.machdesign.bolt_torque(ricemath.machdesign.measured(0.2, 0.02), 0.01, 1000);
  check(abs(v - 2) < 1e-12 && abs(s - 0.2) < 1e-12 && isempty(w), 'uncertain: value and std_dev');
  [v2, s2] = ricemath.machdesign.bolt_torque(0.2, 0.01, 1000);
  check(v2 == 2 && s2 == 0, 'uncertain: two outputs, exact inputs');
  c0 = eye(3);
  [~, s3] = ricemath.machdesign.bolt_torque(ricemath.machdesign.measured(0.2, 0.02), ricemath.machdesign.measured(0.01, 0.001), 1000, 'correlation', c0);
  [~, s4] = ricemath.machdesign.bolt_torque(ricemath.machdesign.measured(0.2, 0.02), ricemath.machdesign.measured(0.01, 0.001), 1000);
  check(s3 == s4, 'uncertain: identity correlation equals none');
  c1 = [1 1 0; 1 1 0; 0 0 1];
  [~, s5] = ricemath.machdesign.bolt_torque(ricemath.machdesign.measured(0.2, 0.02), ricemath.machdesign.measured(0.01, 0.001), 1000, 'correlation', c1);
  check(s5 > s4, 'uncertain: full correlation gives a larger std_dev');
  res = caught(@() ricemath.machdesign.bolt_torque(0.2, 0.01, 1000, 'correlation', [1 0; 0 1]));
  check(~isempty(strfind(res, 'ricemath:machdesign:bad_correlation')), 'uncertain: wrong matrix size (%s)', res);
  res = caught(@() ricemath.machdesign.bolt_torque(ricemath.machdesign.measured(0.2, -1), 0.01, 1000));
  check(~isempty(strfind(res, 'ricemath:machdesign:bad_std_dev')), 'uncertain: negative std_dev (%s)', res);
  [vv, ss] = ricemath.machdesign.bolt_torque(ricemath.machdesign.measured([0.2 0.4], [0.02 0.04]), 0.01, 1000);
  check(isequal(size(vv), [1 2]) && abs(ss(2) - 0.4) < 1e-12, 'uncertain: arrays');
  res = caught(@() ricemath.machdesign.endurance_limit_estimate(ricemath.machdesign.measured(600e6, 1e6)));
  check(~isempty(strfind(res, 'ricemath:machdesign:unavailable')), 'uncertain: a function with settings has no uncertain form (%s)', res);
  check(ricemath.machdesign.helical_spring_active_coils('squared', 10) == ricemath.machdesign.helical_spring_active_coils(2, 10), 'enum: name and number');
  res = caught(@() ricemath.machdesign.helical_spring_active_coils('nonsense', 10));
  check(~isempty(strfind(res, 'bad_argument')), 'enum: unknown name (%s)', res);
end

function test_settings(root)

  lines = read_lines(fullfile(root, 'spec', 'config_cases.tsv'));
  count = 0;
  for i = 1:numel(lines)
    if isempty(lines{i}) || lines{i}(1) == '#', continue; end
    c = strsplit(lines{i}, "\t", 'CollapseDelimiters', false);
    if strcmp(c{1}, 'id'), continue; end
    text = strrep(strrep(strrep(c{3}, '\n', "\n"), '\r', "\r"), '\t', "\t");
    expect = strsplit(c{4}, ' ');
    s = ricemath.machdesign.settings();
    if strcmp(c{2}, 'yaml'), fn = @() ricemath.machdesign.settings_apply_yaml(s, text); else fn = @() ricemath.machdesign.settings_apply_env_text(s, text); end
    count = count + 1;
    if strcmp(expect{1}, 'ok')
      [~, applied] = fn();
      check(applied == str2double(expect{2}), 'config %s: applied %d', c{1}, applied);
      [s, ~] = fn();
    else
      res = caught(fn);
      kind = ['config' lower(regexprep(expect{2}, '([A-Z])', '_$1'))];
      check(~isempty(strfind(res, ['ricemath:machdesign:' kind '|'])), 'config %s: kind %s, got %s', c{1}, kind, res);
      check(~isempty(strfind(res, sprintf('(line %s)', expect{3}))), 'config %s: line %s, got %s', c{1}, expect{3}, res);
    end
    if numel(c) >= 5
      checks = strsplit(c{5}, ';');
      for k = 1:numel(checks)
        if isempty(checks{k}), continue; end
        kv = strsplit(checks{k}, '=');
        vs = str2double(strsplit(kv{2}, ' '));
        [v, sd] = ricemath.machdesign.settings_get(s, kv{1});
        check(v == vs(1) && sd == vs(2), 'config %s: %s = %.17g %.17g', c{1}, kv{1}, v, sd);
      end
    end
  end
  check(count > 20, 'config: only %d cases', count);
  % set, YAML out and in, default settings, describe, environment
  s = ricemath.machdesign.settings_set(ricemath.machdesign.settings(), 'cone_half_angle', 0.6, 0.01);
  [v, sd] = ricemath.machdesign.settings_get(s, 'cone_half_angle');
  check(v == 0.6 && sd == 0.01, 'settings_set');
  s2 = ricemath.machdesign.settings_apply_yaml(ricemath.machdesign.settings(), ricemath.machdesign.settings_yaml(s));
  check(strcmp(ricemath.machdesign.settings_yaml(s2), ricemath.machdesign.settings_yaml(s)), 'settings_yaml: the text applies to give the same text');
end

function test_default_and_environment()

  base = ricemath.machdesign.bearing_l10_life_with('ball', 1e4, 2e3);
  s = ricemath.machdesign.settings_set(ricemath.machdesign.settings(), 'bearing_exponent_ball', 4, 0);
  changed = ricemath.machdesign.bearing_l10_life_with('ball', 1e4, 2e3, 'settings', s);
  check(abs(changed - (1e4 / 2e3)^4) < 1e-9 * changed && changed ~= base, 'settings argument changes the result');
  check(ricemath.machdesign.bearing_l10_life_with('ball', 1e4, 2e3) == base, 'the settings argument does not change the default');
  ricemath.machdesign.set_default_settings(s);
  check(ricemath.machdesign.bearing_l10_life_with('ball', 1e4, 2e3) == changed, 'set_default_settings');
  check(ricemath.machdesign.settings_get(ricemath.machdesign.default_settings(), 'bearing_exponent_ball') == 4, 'default_settings');
  ricemath.machdesign.set_default_settings([]);
  check(ricemath.machdesign.bearing_l10_life_with('ball', 1e4, 2e3) == base, 'the default settings can be reset');
  res = caught(@() ricemath.machdesign.set_default_settings(uint8([1 2 3])));
  check(~isempty(strfind(res, 'bad_argument')), 'a wrong settings block is refused (%s)', res);
  setenv('RICEMATH_MACHDESIGN_BEARING_EXPONENT_BALL', '3.25');
  e = ricemath.machdesign.settings_from_env();
  check(abs(ricemath.machdesign.settings_get(e, 'bearing_exponent_ball') - 3.25) < 1e-15, 'settings_from_env');
  ricemath.machdesign.set_default_settings([]);
  check(abs(ricemath.machdesign.settings_get(ricemath.machdesign.default_settings(), 'bearing_exponent_ball') - 3.25) < 1e-15, 'the environment is read at the first use');
  unsetenv('RICEMATH_MACHDESIGN_BEARING_EXPONENT_BALL');
  ricemath.machdesign.set_default_settings([]);
  path = [tempname() '.yml'];
  fid = fopen(path, 'w'); fprintf(fid, 'machdesign:\n  bearing_exponent_ball: 3.5\n'); fclose(fid);
  f = ricemath.machdesign.settings_from_file(path);
  delete(path);
  check(ricemath.machdesign.settings_get(f, 'bearing_exponent_ball') == 3.5, 'settings_from_file');
  res = caught(@() ricemath.machdesign.settings_from_file([path '.missing']));
  check(~isempty(strfind(res, 'ricemath:machdesign:file')), 'a missing file is an error (%s)', res);
  rows = ricemath.machdesign.describe(f);
  idx = find(strcmp({rows.key}, 'bearing_exponent_ball'));
  check(numel(rows) > 3 && rows(idx).value == 3.5 && ~isempty(rows(idx).citation), 'describe');
end

function values = reference_numbers(text)
  % Read numbers from the oracle's Rust debug expressions, ignoring field names.
  tokens = regexp(text, '(?<![A-Za-z_0-9])[-+]?(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:[eE][-+]?[0-9]+)?', 'match');
  values = str2double(tokens);
end

function test_task_replay(root)
  % Given generated oracle rows, when aggregate calls run, then every output agrees.
  names = {'bolted_joint', 'clamped_member_stiffness', 'clamped_member_stiffness_with', ...
    'fillet_weld_group_stress', 'hertz_sphere_contact', 'hertz_cylinder_contact', ...
    'marin_endurance_limit', 'palmgren_miner_damage'};
  counts = zeros(size(names));
  lines = read_lines(fullfile(root, 'tests', 'data', 'plain_api.tsv'));
  for i = 1:numel(lines)
    cols = strsplit(lines{i}, "\t");
    if numel(cols) ~= 2, continue; end
    token = regexp(cols{1}, '^(\w+)\(', 'tokens');
    if isempty(token), continue; end
    name = token{1}{1};
    which = find(strcmp(name, names));
    if isempty(which), continue; end
    v = reference_numbers(cols{1});
    expected = reference_numbers(cols{2});
    args = num2cell(v);
    nout = numel(expected);
    if ~isempty(strfind(name, 'clamped_member'))
      args = {v(1), v(2), v(3:2:end), v(4:2:end)};
      if strcmp(name, 'clamped_member_stiffness_with')
        args = [{ricemath.machdesign.settings()}, args];
      end
    elseif strcmp(name, 'palmgren_miner_damage')
      half = numel(v) / 2;
      args = {v(1:half), v(half + 1:end)};
    elseif strcmp(name, 'fillet_weld_group_stress')
      nw = (numel(v) - 6) / 5;
      args = [{reshape(v(1:5 * nw), 5, nw)'}, num2cell(v(5 * nw + 1:end))];
    elseif strcmp(name, 'marin_endurance_limit')
      nout = 2;
    end
    results = cell(1, nout);
    [results{:}] = ricemath.machdesign.(name)(args{:});
    if strcmp(name, 'marin_endurance_limit')
      check(isequal(results{2}, ones(1, 6)), 'Marin used flags');
      results = results(1);
    end
    actual = cell2mat(results);
    check(numel(actual) == numel(expected) && all(abs(actual - expected) <= 1e-9 * max(abs(expected), realmin)), ...
      'aggregate replay %s row %d', name, i);
    counts(which) = counts(which) + 1;
  end
  check(all(counts >= 2), 'aggregate replay: each wrapper has two oracle rows');
end

function test_task_arrays(root)
  % Given oracle inputs, when batch aliases receive arrays, then each element matches its reference.
  names = {'bolt_torque', 'endurance_limit_estimate', 'endurance_limit_estimate_with', ...
    'gear_tooth_bending_stress', 'helical_spring_rate', 'helical_spring_stress', ...
    'octahedral_shear_stress', 'tresca_stress'};
  counts = zeros(size(names));
  lines = read_lines(fullfile(root, 'tests', 'data', 'plain_api.tsv'));
  for i = 1:numel(lines)
    cols = strsplit(lines{i}, "\t");
    if numel(cols) ~= 2, continue; end
    token = regexp(cols{1}, '^(\w+)\(', 'tokens');
    if isempty(token), continue; end
    name = token{1}{1};
    which = find(strcmp(name, names));
    if isempty(which), continue; end
    inputs = reference_numbers(cols{1});
    expected = reference_numbers(cols{2});
    args = cellfun(@(v) [v; v], num2cell(inputs), 'UniformOutput', false);
    if strcmp(name, 'endurance_limit_estimate_with')
      name = 'endurance_limit_estimate';
      args = [args, {'settings', ricemath.machdesign.settings()}];
    end
    actual = ricemath.machdesign.(name)(args{:});
    check(isequal(size(actual), [2 1]) && all(abs(actual - expected) <= 1e-9 * abs(expected)), ...
      'array replay %s row %d', name, i);
    counts(which) = counts(which) + 1;
  end
  check(all(counts >= 2), 'array replay: each alias has two oracle rows');
end

function test_task_edges()
  % Given optional values and malformed inputs, then marshalling preserves absence and rejects unsafe shapes.
  s = ricemath.machdesign.settings();
  exponent = ricemath.machdesign.settings_get(s, 'bearing_exponent_ball');
  changed = ricemath.machdesign.settings_set_fraction(s, 'bearing_exponent_ball', int64(exponent + 1), int64(1));
  check(ricemath.machdesign.settings_get(changed, 'bearing_exponent_ball') == exponent + 1, 'fraction setting');
  check(ricemath.machdesign.settings_get(s, 'bearing_exponent_ball') == exponent, 'fraction leaves input unchanged');
  fingerprint = ricemath.machdesign.settings_fingerprint(s);
  check(isa(fingerprint, 'uint64') && isscalar(fingerprint), 'fingerprint is uint64');
  copy = ricemath.machdesign.settings_apply_yaml(s, ricemath.machdesign.settings_yaml(s));
  check(isequal(fingerprint, ricemath.machdesign.settings_fingerprint(copy)), 'fingerprint round trip');
  check(fingerprint ~= ricemath.machdesign.settings_fingerprint(changed), 'fingerprint changes with settings');
  text = ricemath.machdesign.settings_yaml(s);
  check(~isempty(strfind(caught(@() ricemath.machdesign.settings_set_fraction(s, 'bearing_exponent_ball', int64(1), int64(0))), 'ricemath:machdesign:')), 'zero denominator');
  check(strcmp(text, ricemath.machdesign.settings_yaml(s)), 'failed fraction leaves input unchanged');
  check(~isempty(strfind(caught(@() ricemath.machdesign.settings_set_fraction(s, 'bearing_exponent_ball', 1, 1)), 'bad_argument')), 'fraction requires int64');
  [v, used] = ricemath.machdesign.marin_endurance_limit(exponent, [], [], [], [], [], []);
  check(v == exponent && ~any(used), 'absent Marin factors');
  check(~isempty(strfind(caught(@() ricemath.machdesign.clamped_member_stiffness(1, 1, [1 1], 1)), 'length_mismatch')), 'layer length mismatch');
  check(~isempty(strfind(caught(@() ricemath.machdesign.palmgren_miner_damage([1 1], 1)), 'ricemath:machdesign:')), 'cycle length mismatch');
  check(~isempty(strfind(caught(@() ricemath.machdesign.hertz_sphere_contact(1, 1, 0, [], 1, 0, [])), 'ricemath:machdesign:')), 'both bodies flat');
  check(~isempty(strfind(caught(@() ricemath.machdesign.hertz_sphere_contact(1, 1, 0, [1 1], 1, 0, [])), 'bad_argument')), 'optional input must be scalar');
  check(~isempty(strfind(caught(@() ricemath.machdesign.bolted_joint(1, 1, 1, 1, 1, 1, NaN)), 'bad_argument')), 'invalid bolt count');
  check(~isempty(strfind(caught(@() ricemath.machdesign.bolted_joint(1, 1, 1, 1, 1, 1, 1 / 2)), 'bad_argument')), 'fractional bolt count');
  check(~isempty(strfind(caught(@() ricemath.machdesign.fillet_weld_group_stress(ones(2, 4), 1, 1, 1, 1, 1, 1)), 'bad_argument')), 'weld columns');
  check(~isempty(strfind(caught(@() ricemath.machdesign.palmgren_miner_damage(sparse(1), 1)), 'bad_argument')), 'sparse input');
end

global FAILS CHECKS
FAILS = 0; CHECKS = 0;
mex_dir = getenv('RICEMATH_MEX_DIR');
if isempty(mex_dir)
  error('run_tests: set RICEMATH_MEX_DIR to the folder of ricemath_machdesign_mex');
end
root = pwd();
addpath(mex_dir);
addpath(fullfile(root, 'matlab'));
test_coverage(root);
test_replay(root);
test_task_replay(root);
test_task_arrays(root);
test_task_edges();
test_invalid_inputs(root);
test_arrays_and_uncertainty();
test_settings(root);
test_default_and_environment();
fprintf('%d checks, %d failed\n', CHECKS, FAILS);
if FAILS > 0, exit(1); end
