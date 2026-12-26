function m = measured(value, std_dev)
  % MEASURED  A number with a standard deviation: m = ricemath.machdesign.measured(value, std_dev).
  %   Arrays of the same size give a struct array. A standard deviation of 0 is an exact number.
  if nargin < 2, std_dev = 0; end
  if isscalar(std_dev), std_dev = repmat(std_dev, size(value)); end
  if ~isequal(size(value), size(std_dev))
    error('ricemath:machdesign:length_mismatch', 'measured: value and std_dev have different sizes');
  end
  m = struct('value', num2cell(value), 'std_dev', num2cell(std_dev));
  m = reshape(m, size(value));
end
