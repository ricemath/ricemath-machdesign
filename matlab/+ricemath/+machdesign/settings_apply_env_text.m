function [block, applied] = settings_apply_env_text(block, text)
  % SETTINGS_APPLY_ENV_TEXT  Apply the text of a `.env` file; applied is the number of lines used.
  [block, applied] = ricemath_machdesign_mex('settings_apply_env_text', block, text);
end
