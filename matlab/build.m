function build(library_folder)
  % BUILD  Build the MEX file in this folder (MATLAB or GNU Octave). Run it from the folder matlab/.
  %   build('/path/to/target/release') -- the folder that has libricemath_machdesign_capi.a
  %   (make it with: cargo build --release -p ricemath-machdesign-capi).
  here = fileparts(mfilename('fullpath'));
  library = fullfile(library_folder, 'libricemath_machdesign_capi.a');
  if ~exist(library, 'file')
    error('ricemath:machdesign:file', 'build: missing library %s', library);
  end
  include = ['-I' fullfile(here, '..', 'capi', 'include')];
  source = fullfile(here, 'src', 'ricemath_mex.c');
  if exist('OCTAVE_VERSION', 'builtin')
    mkoctfile('--mex', include, '-o', fullfile(here, 'ricemath_machdesign_mex.mex'), source, library, '-lpthread', '-ldl', '-lm');
  else
    mex(include, '-outdir', here, source, library, '-lpthread', '-ldl');
  end
end
