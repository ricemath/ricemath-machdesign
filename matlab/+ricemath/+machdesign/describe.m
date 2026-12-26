function rows = describe(block)
  % DESCRIBE  Which numbers are in use: a struct array with key, value, std_dev, unit, citation and text.
  %   describe() uses the default settings; describe(block) a given block.
  if nargin < 1, block = ricemath.machdesign.default_settings(); end
  n = ricemath_machdesign_mex('settings_info_count');
  rows = struct('key', {}, 'value', {}, 'std_dev', {}, 'unit', {}, 'citation', {}, 'locator', {}, 'text', {}, 'exact', {});
  for i = 1:n
    [key, unit, citation, locator, text, exact] = ricemath_machdesign_mex('settings_info', i);
    try
      [v, s] = ricemath_machdesign_mex('settings_get', block, key);
    catch
      v = NaN; s = NaN; % the key names a calibration set: it has no single value
    end
    rows(end + 1) = struct('key', key, 'value', v, 'std_dev', s, 'unit', unit, 'citation', citation, ...
                           'locator', locator, 'text', text, 'exact', exact == 1); %#ok<AGROW>
  end
end
