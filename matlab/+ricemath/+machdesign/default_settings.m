function block = default_settings(new)
  % DEFAULT_SETTINGS  The settings that a call uses when it has no 'settings' argument.
  %   First use: the defaults, then the file that RICEMATH_CONFIG names, then the variables RICEMATH_MACHDESIGN_*.
  %   default_settings(block) sets them (use set_default_settings); default_settings([]) reads the sources again.
  persistent current
  if nargin > 0
    current = new;
  end
  if isempty(current)
    current = ricemath.machdesign.settings();
    path = getenv('RICEMATH_CONFIG');
    if ~isempty(path)
      current = ricemath.machdesign.settings_from_file(path, current);
    end
    current = ricemath.machdesign.settings_from_env(current);
  end
  block = current;
end
