function test_replay()
    % TEST_REPLAY Octave replay of every fixture row of the Rust core (part 3).
    %
    %   test('test_replay') runs the %!test blocks below. The file RICEMATH_SHT_RESULTS holds
    %   one R line for each fixture row, written by the example fixture_results of the wasm
    %   crate. Each line is run through the public wrappers. The status, the result bits
    %   (a NaN by its bits) and the detail field must equal the line. A detail field of
    %   - means that the C function sets none. No value is typed here.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function lines = result_lines()
%!  % The R lines of the results file as a cell array of field cells, and the END count.
%!  path = getenv('RICEMATH_SHT_RESULTS');
%!  assert(~isempty(path), 'RICEMATH_SHT_RESULTS is not set: no fixture results file');
%!  text = strsplit(fileread(path), "\n");
%!  lines = struct('rows', {{}}, 'end_count', -1);
%!  for k = 1:numel(text)
%!    f = strsplit(text{k}, "\t");
%!    if numel(f) == 8 && strcmp(f{1}, 'R')
%!      lines.rows{end + 1} = f;
%!    elseif numel(f) == 2 && strcmp(f{1}, 'END')
%!      lines.end_count = str2double(f{2});
%!    end
%!  end
%!endfunction
%!function args = split_args(text)
%!  % Integer i<n>, slice n<k> followed by k numbers, text t<hex>, number as hex bits.
%!  tok = strsplit(text, ',');
%!  args = {};
%!  k = 1;
%!  while k <= numel(tok)
%!    t = tok{k};
%!    if t(1) == 'i'
%!      args{end + 1} = str2double(t(2:end));
%!    elseif t(1) == 'n'
%!      count = str2double(t(2:end));
%!      args{end + 1} = cellfun(@hex_value, tok(k + 1:k + count))(:);
%!      k = k + count;
%!    elseif t(1) == 't'
%!      args{end + 1} = char(hex2dec(reshape(t(2:end), 2, [])')');
%!    else
%!      args{end + 1} = hex_value(t);
%!    end
%!    k = k + 1;
%!  end
%!endfunction
%!function v = hex_value(text)
%!  v = typecast(hex_bits(text), 'double');
%!endfunction
%!function b = hex_bits(text)
%!  b = uint64(hex2dec(text(1:8))) * uint64(2^32) + uint64(hex2dec(text(9:16)));
%!endfunction
%!function c = as_complex(v)
%!  c = complex(v(1:2:end), v(2:2:end));
%!endfunction
%!function v = interleave(c)
%!  v = reshape([real(c(:))'; imag(c(:))'], 1, []);
%!endfunction
%!function b = bits(varargin)
%!  b = typecast(cell2mat(cellfun(@(x) double(x(:))', varargin, 'UniformOutput', false)), 'uint64');
%!endfunction
%!function names = bound_names()
%!  % The functions that this replay binds: the functions of the fixture file.
%!  names = {'equal_area_rings', 'gauss_legendre_rings', 'legendre_column', ...
%!           'legendre_value', 'polar', 'power_spectrum', 'ring_weights', 'rotate', ...
%!           'spin_value', 'synthesis_at', 'wigner_d'};
%!endfunction
%!function out = run_wrapper(name, a)
%!  % Calls the public wrapper and returns the result bits in the order of the R line.
%!  kinds = {'gauss_legendre', 'clenshaw_curtis', 'fejer', 'driscoll_healy'};
%!  switch name
%!    case 'equal_area_rings'
%!      out = bits(ricemath.sht.equal_area_rings(a{1}));
%!    case 'gauss_legendre_rings'
%!      [c, w] = ricemath.sht.gauss_legendre_rings(a{1});
%!      out = bits(c, w);
%!    case 'legendre_column'
%!      out = bits(ricemath.sht.legendre_column(a{1}, a{3}, a{2} - a{1} + 1));
%!    case 'legendre_value'
%!      out = bits(ricemath.sht.legendre_value(a{:}));
%!    case 'polar'
%!      p = ricemath.sht.polar(a{:});
%!      out = bits(p.amplitude, p.amplitude_std_dev, p.phase, p.phase_std_dev);
%!    case 'power_spectrum'
%!      out = bits(ricemath.sht.power_spectrum(as_complex(a{2}), a{1}));
%!    case 'ring_weights'
%!      [~, w] = ricemath.sht.ring_weights(find(strcmp(kinds, a{1})) - 1, a{2}, 1);
%!      out = bits(w);
%!    case 'rotate'
%!      out = bits(interleave(ricemath.sht.rotate(as_complex(a{5}), a{1}, a{2}, a{3}, a{4})));
%!    case 'spin_value'
%!      out = bits(ricemath.sht.spin_value(a{:}));
%!    case 'synthesis_at'
%!      out = bits(ricemath.sht.synthesis_at(as_complex(a{4}), a{1}, a{2}, a{3}));
%!    case 'wigner_d'
%!      out = bits(ricemath.sht.wigner_d(a{:}));
%!    otherwise
%!      error('no wrapper bound for %s', name);
%!  end
%!endfunction
%!function [status, detail, out] = replay_line(f)
%!  % Runs one R line. status and detail come from the error of the wrapper.
%!  parts = strsplit(f{4}, ':');
%!  status = 0;
%!  detail = '-';
%!  out = uint64([]);
%!  try
%!    out = run_wrapper(parts{1}, split_args(f{5}));
%!  catch caught
%!    kinds = {'invalid', 'length', 'overflow', 'null', 'internal'};
%!    status = find(strcmp(strcat('ricemath:sht:', kinds), caught.identifier));
%!    assert(~isempty(status), caught.message);
%!    text = regexprep(caught.message, '^ricemath_sht_mex: ', '');
%!    detail = 'argument';
%!    assert(~isempty(strfind(text, ': ')), caught.message);
%!  end
%!endfunction
%!function want = want_bits(field)
%!  % A - is an empty list, not a hex number.
%!  if strcmp(field, '-')
%!    want = uint64([]);
%!  else
%!    want = cellfun(@hex_bits, strsplit(field, ','));
%!  end
%!endfunction

%!test
%! % Given the results file, every R line has the same status, bits and detail field.
%! tic;
%! lines = result_lines();
%! diffs = {};
%! for k = 1:numel(lines.rows)
%!   f = lines.rows{k};
%!   [status, detail, out] = replay_line(f);
%!   same = (status == str2double(f{7})) && strcmp(detail, f{8});
%!   if same && status == 0
%!     want = want_bits(f{6});
%!     same = isequal(size(out), size(want)) && all(out == want);
%!   end
%!   if ~same
%!     diffs{end + 1} = sprintf('line %d, %s', k, f{4});
%!   end
%! end
%! printf('replayed %d lines, %d differences, %.1f seconds\n', ...
%!        numel(lines.rows), numel(diffs), toc);
%! for k = 1:min(10, numel(diffs))
%!   printf('difference: %s\n', diffs{k});
%! end
%! assert(numel(diffs), 0);

%!test
%! % Given RICEMATH_SHT_RESULTS unset, the replay fails with a message naming the variable.
%! saved = getenv('RICEMATH_SHT_RESULTS');
%! setenv('RICEMATH_SHT_RESULTS', '');
%! message = '';
%! try
%!   result_lines();
%! catch caught
%!   message = caught.message;
%! end
%! setenv('RICEMATH_SHT_RESULTS', saved);
%! assert(~isempty(strfind(message, 'RICEMATH_SHT_RESULTS')), message);

%!test
%! % The count of R lines equals the END line, and every bound function has a line.
%! lines = result_lines();
%! assert(numel(lines.rows), lines.end_count);
%! seen = cellfun(@(f) strtok(f{4}, ':'), lines.rows, 'UniformOutput', false);
%! assert(sort(unique(seen)), sort(bound_names()));

%!test
%! % The wrappers with no fixture row are a fixed list: a new or lost wrapper fails here.
%! here = fileparts(which('ricemath_sht_call'));
%! files = dir(fullfile(here, '..', 'generated', '+ricemath', '+sht', '*.m'));
%! names = cellfun(@(n) n(1:end - 2), {files.name}, 'UniformOutput', false);
%! assert(all(ismember(bound_names(), names)));
%! unbound = sort(setdiff(names, bound_names()));
%! expected = {'analysis', 'analysis_u', 'apodised_cap', 'apodised_cap_work_len', ...
%!             'decouple_work_len', 'vector_work_len', 'coefficient_index', 'equal_area_pixels', ...
%!             'grid_scratch_len', 'power_spectrum_u', 'rotate_u', 'spin_analysis', ...
%!             'spin_analysis_refined', 'spin_analysis_u', 'spin_coefficient_index', ...
%!             'spin_column', 'spin_scratch_len', 'spin_synthesis', 'spin_synthesis_u', ...
%!             'synthesis', 'synthesis_u', 'version', ...
%!             'apodised_cap_spectrum', 'bin_matrix', 'bin_spectrum', 'clebsch_gordan', ...
%!             'decouple', 'decouple_u', 'divergence', 'gaunt', ...
%!             'gaussian_smooth', 'gaussian_smooth_u', 'gradient_field', ...
%!             'inverse_laplacian', 'inverse_laplacian_u', 'laplacian', ...
%!             'laplacian_u', 'mask_coupling', 'vector_analysis', ...
%!             'vector_synthesis', 'vertical_curl', 'wigner_3j', ...
%!             'wigner_3j_all', 'wigner_3j_range'};
%! assert(unbound, sort(expected));
