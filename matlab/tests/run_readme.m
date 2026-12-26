% Runs the example of matlab/README.md and compares what it prints with the text block that follows it.
% Usage (from the repository root): RICEMATH_MEX_DIR=<folder> octave-cli --no-gui matlab/tests/run_readme.m
% With RICEMATH_WRITE_OUTPUT=<file> it writes the printed text to that file instead of comparing.
root = pwd();
addpath(getenv('RICEMATH_MEX_DIR'));
addpath(fullfile(root, 'matlab'));
page = fileread(fullfile(root, 'matlab', 'README.md'));
if isempty(strfind(page, '<!-- user-page -->')), error('README.md has no user-page mark'); end
tok = regexp(page, '```matlab\n% example\n(.*?)```\n\nThe example prints:\n\n```text\n(.*?)```', 'tokens', 'once');
if isempty(tok), error('README.md: no example with its output'); end
printed = evalc(tok{1});
target = getenv('RICEMATH_WRITE_OUTPUT');
if ~isempty(target)
  fid = fopen(target, 'w'); fputs(fid, printed); fclose(fid);
  return
end
if ~strcmp(strtrim(printed), strtrim(tok{2}))
  fprintf('README example prints:\n%s\nbut the page says:\n%s\n', printed, tok{2});
  exit(1);
end
disp('README example: ok');
