function [block, applied] = settings_apply_yaml(block, text)
  % SETTINGS_APPLY_YAML  Apply the `machdesign` section of config text; applied is the number of lines used.
  %   Nothing changes when there is an error.
  [block, applied] = ricemath_machdesign_mex('settings_apply_yaml', block, text);
end
