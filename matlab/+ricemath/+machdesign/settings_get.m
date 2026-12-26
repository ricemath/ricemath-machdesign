function [value, std_dev] = settings_get(block, key)
  % SETTINGS_GET  Value and standard deviation of one setting: [v, sd] = settings_get(block, key).
  [value, std_dev] = ricemath_machdesign_mex('settings_get', block, key);
end
