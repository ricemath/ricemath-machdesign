function set_default_settings(block)
  % SET_DEFAULT_SETTINGS  Set the settings that a call uses without a 'settings' argument.
  %   An empty argument reads the sources again (defaults, file, environment).
  if ~isempty(block)
    ricemath_machdesign_mex('settings_validate', block);
  end
  ricemath.machdesign.default_settings(block);
end
