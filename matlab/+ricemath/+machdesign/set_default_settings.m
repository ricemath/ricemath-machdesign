function set_default_settings(block)
  % SET_DEFAULT_SETTINGS  Set the settings that a call uses without a 'settings' argument.
  %   An empty argument gives the sources again (defaults, file, environment).
  ricemath_machdesign_mex('settings_validate', ricemath.machdesign.settings_check(block));
  default_settings_store(block);
end
