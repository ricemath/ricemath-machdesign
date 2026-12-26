function block = settings_from_file(path, base)
  % SETTINGS_FROM_FILE  Defaults (or a copy of `base`), then the `machdesign` section of a YAML file.
  if nargin < 2, base = ricemath.machdesign.settings(); end
  fid = fopen(path, 'r');
  if fid < 0
    error('ricemath:machdesign:file', 'settings_from_file: cannot read %s', path);
  end
  text = fread(fid, Inf, 'uint8=>char')';
  fclose(fid);
  block = ricemath.machdesign.settings_apply_yaml(base, text);
end
