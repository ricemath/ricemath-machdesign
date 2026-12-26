function block = default_settings()
  % DEFAULT_SETTINGS  The settings that a call uses when it has no 'settings' argument.
  %   First use: the defaults, then the file that RICEMATH_CONFIG names, then the variables RICEMATH_MACHDESIGN_*.
  %   Change them with set_default_settings.
  persistent current
  if isempty(current)
    current = ricemath.machdesign.settings();
    path = getenv('RICEMATH_CONFIG');
    if ~isempty(path)
      current = ricemath.machdesign.settings_from_file(path, current);
    end
    current = ricemath.machdesign.settings_from_env(current);
  end
  block = current;
  if nargin > 0
    current = []; % not reachable by the call syntax; see set_default_settings
  end
end
