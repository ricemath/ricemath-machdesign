function block = settings_from_env(base)
  % SETTINGS_FROM_ENV  Defaults (or a copy of `base`), then each variable RICEMATH_MACHDESIGN_* (sorted by name).
  if nargin < 1, base = ricemath.machdesign.settings(); end
  block = base;
  pairs = ricemath_machdesign_mex('environ');
  if isempty(pairs), return; end
  [~, order] = sort(pairs(:, 1));
  for i = order(:)'
    block = ricemath_machdesign_mex('settings_apply_env_var', block, pairs{i, 1}, pairs{i, 2});
  end
end
