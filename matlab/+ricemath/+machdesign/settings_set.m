function block = settings_set(block, key, value, std_dev)
  % SETTINGS_SET  A copy of the settings block with one value set: settings_set(block, key, value, std_dev).
  %   With a calibration set key: settings_set(block, key, 'set_key').
  if nargin < 4, std_dev = 0; end
  if ischar(value)
    block = ricemath_machdesign_mex('settings_set_named', block, key, value);
  else
    block = ricemath_machdesign_mex('settings_set', block, key, value, std_dev);
  end
end
