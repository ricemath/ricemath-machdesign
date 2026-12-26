function varargout = invoke(name, nout, args, opts)
  % INVOKE  The one routine behind each function of the package (the generated files call it).
  %   Reads the name-value arguments 'settings' and 'correlation', turns kind names into numbers,
  %   gives scalars the size of the arrays, and calls the MEX gateway.
  [lead, lead_names, n_in, n_out, has_u, uses_settings] = ricemath_machdesign_mex('info', name);
  settings = []; correlation = [];
  if mod(numel(opts), 2) ~= 0
    error('ricemath:machdesign:bad_argument', '%s: name-value arguments come in pairs', name);
  end
  for i = 1:2:numel(opts)
    option = lower(char(opts{i}));
    if strcmp(option, 'settings')
      settings = opts{i + 1};
    elseif strcmp(option, 'correlation')
      correlation = opts{i + 1};
    else
      error('ricemath:machdesign:bad_argument', '%s: unknown option %s', name, option);
    end
  end
  nlead = numel(lead);
  if numel(args) ~= nlead + n_in
    error('ricemath:machdesign:bad_argument', '%s: %d arguments expected, %d given', name, nlead + n_in, numel(args));
  end
  names = strsplit(lead_names, ' ');
  leads = args(1:nlead);
  for i = 1:nlead
    if lead(i) == 'e' && ischar(leads{i})
      leads{i} = ricemath_machdesign_mex('enum', names{i}, lower(leads{i}));
    end
  end
  ins = args(nlead + 1:end);
  is_measured = cellfun(@(x) isstruct(x) && isfield(x, 'value') && isfield(x, 'std_dev'), ins);
  if has_u && (any(is_measured) || ~isempty(correlation) || nout >= 2)
    [varargout{1:3}] = uncertain(name, ins, is_measured, correlation, n_in);
    varargout = varargout(1:max(nout, 1));
    return
  end
  if any(is_measured) || ~isempty(correlation)
    error('ricemath:machdesign:unavailable', '%s: no form with uncertain numbers', name);
  end
  if uses_settings && isempty(settings)
    settings = ricemath.machdesign.default_settings();
  end
  if nout > n_out
    error('ricemath:machdesign:bad_argument', '%s: at most %d outputs', name, n_out);
  end
  [varargout{1:max(nout, 1)}] = ricemath_machdesign_mex('call', name, settings, leads, ins);
end

function [value, sd, warning] = uncertain(name, ins, is_measured, correlation, n)
  v = cell(1, n); s = cell(1, n); sizes = {};
  for i = 1:n
    if is_measured(i)
      v{i} = reshape([ins{i}.value], size(ins{i})); s{i} = reshape([ins{i}.std_dev], size(ins{i}));
    else
      v{i} = double(ins{i}); s{i} = zeros(size(v{i}));
    end
    if numel(v{i}) ~= 1, sizes{end + 1} = size(v{i}); end %#ok<AGROW>
  end
  shape = [1 1];
  if ~isempty(sizes)
    shape = sizes{1};
    for i = 2:numel(sizes)
      if ~isequal(sizes{i}, shape)
        error('ricemath:machdesign:length_mismatch', '%s: the arrays have different sizes', name);
      end
    end
  end
  count = prod(shape);
  value = zeros(shape); sd = zeros(shape); warning = cell(shape);
  for j = 1:count
    pv = zeros(1, n); ps = zeros(1, n);
    for i = 1:n
      if numel(v{i}) == 1, pv(i) = v{i}; ps(i) = s{i}; else pv(i) = v{i}(j); ps(i) = s{i}(j); end
    end
    [value(j), sd(j), kind, input] = ricemath_machdesign_mex('unc', name, pv, ps, correlation);
    warning{j} = '';
    if kind == 1, warning{j} = ['near_limit: ' input]; end
    if kind == 2, warning{j} = ['outside_calibration: ' input]; end
  end
  if count == 1, warning = warning{1}; end
end
