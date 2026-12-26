function text = settings_yaml(block)
  % SETTINGS_YAML  The settings as config text (it can be applied again with settings_apply_yaml).
  text = ricemath_machdesign_mex('settings_yaml', block);
end
