function test_shapes()
    % TEST_SHAPES Octave tests of the wrappers of the slice and buffer functions (part 2).
    %
    %   test('test_shapes') runs the %!test blocks below. A function that has rows in the
    %   results file of the Rust core (RICEMATH_SHT_RESULTS, written by the example
    %   fixture_results of the wasm crate) is compared with the bits of that one Rust run;
    %   no value is typed. The other functions have no rows there: each is compared with
    %   the bits of the plain Rust function (the value path of an _u function) or with the
    %   Rust function that gives the same numbers.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function row = rust_row(name)
%!  % First f64 result line of a function with status 0: struct with args and bits.
%!  path = getenv('RICEMATH_SHT_RESULTS');
%!  assert(~isempty(path), 'RICEMATH_SHT_RESULTS is not set');
%!  lines = strsplit(fileread(path), "\n");
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) == 8 && strcmp(f{1}, 'R') && strcmp(f{2}, 'f64') ...
%!        && strncmp(f{4}, [name ':'], numel(name) + 1) && strcmp(f{7}, '0')
%!      row.args = split_args(f{5});
%!      row.bits = cellfun(@hex_bits, strsplit(f{6}, ','));
%!      return;
%!    end
%!  end
%!  error('no result line for %s', name);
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
%!  b = typecast(cell2mat(cellfun(@(x) x(:)', varargin, 'UniformOutput', false)), 'uint64');
%!endfunction
%!function c = coeffs()
%!  c = [1; 0.5; complex(0.25, 0.125)];
%!endfunction
%!function m = spin_map()
%!  k = (1:12)';
%!  m = complex(k / 10, (k - 6) / 20);
%!endfunction
%!function m = real_map()
%!  m = [0.5; -0.25; 1; 0.125; 0.75; -1];
%!endfunction
%!function check_error(id, fn, varargin)
%!  try
%!    fn(varargin{:});
%!  catch err
%!    assert(err.identifier, id);
%!    return;
%!  end
%!  error('no error, wanted %s', id);
%!endfunction

%!test
%! % gauss_legendre_rings: bits of the Rust core.
%! row = rust_row('gauss_legendre_rings');
%! [c, w] = ricemath.sht.gauss_legendre_rings(row.args{1});
%! assert(bits(c, w), row.bits);

%!test
%! % legendre_column: bits of the Rust core; the Rust order is m, top degree, cosine and
%! % the C buffer has top - m + 1 elements.
%! row = rust_row('legendre_column');
%! len = row.args{2} - row.args{1} + 1;
%! out = ricemath.sht.legendre_column(row.args{1}, row.args{3}, len);
%! assert(bits(out), row.bits);

%!test
%! % wigner_d: bits of the Rust core.
%! row = rust_row('wigner_d');
%! out = ricemath.sht.wigner_d(row.args{:});
%! assert(bits(out), row.bits);

%!test
%! % rotate: bits of the Rust core; the Rust order is top, three angles, coefficients.
%! row = rust_row('rotate');
%! a = row.args;
%! out = ricemath.sht.rotate(as_complex(a{5}), a{1}, a{2}, a{3}, a{4});
%! assert(bits(interleave(out)), row.bits);

%!test
%! % power_spectrum: bits of the Rust core.
%! row = rust_row('power_spectrum');
%! out = ricemath.sht.power_spectrum(as_complex(row.args{2}), row.args{1});
%! assert(bits(out), row.bits);

%!test
%! % synthesis_at: bits of the Rust core.
%! row = rust_row('synthesis_at');
%! a = row.args;
%! out = ricemath.sht.synthesis_at(as_complex(a{4}), a{1}, a{2}, a{3});
%! assert(bits(out), row.bits);

%!test
%! % ring_weights: weight bits of the Rust core; the family name gives the grid kind.
%! row = rust_row('ring_weights');
%! kinds = {'gauss_legendre', 'clenshaw_curtis', 'fejer', 'driscoll_healy'};
%! kind = find(strcmp(kinds, row.args{1})) - 1;
%! [c, w] = ricemath.sht.ring_weights(kind, row.args{2}, 1);
%! assert(size(c), [row.args{2} 1]);
%! assert(bits(w), row.bits);

%!test
%! % equal_area_rings: bits of the Rust core.
%! row = rust_row('equal_area_rings');
%! out = ricemath.sht.equal_area_rings(row.args{1});
%! assert(bits(out), row.bits);

%!test
%! % The _u value path has the bits of the plain Rust function.
%! m = ricemath.sht.synthesis(coeffs(), 1, 0, 2, 3);
%! [mu, un] = ricemath.sht.synthesis_u(coeffs(), 0.01, 1, 0, 2, 3);
%! assert(bits(mu), bits(m));
%! assert(size(un), [6 1]);
%! a = ricemath.sht.analysis(real_map(), 0, 2, 3, 1);
%! [au, var] = ricemath.sht.analysis_u(real_map(), 0.01, 0, 2, 3, 1);
%! assert(bits(interleave(au)), bits(interleave(a)));
%! assert(size(var), [3 3]);
%! r = ricemath.sht.rotate(coeffs(), 1, 0.1, 0.2, 0.3);
%! [ru, rv] = ricemath.sht.rotate_u(coeffs(), 0.01, 1, 0.1, 0.2, 0.3);
%! assert(bits(interleave(ru)), bits(interleave(r)));
%! assert(size(rv), [3 3]);
%! p = ricemath.sht.power_spectrum(coeffs(), 1);
%! [pu, pe, pb] = ricemath.sht.power_spectrum_u(coeffs(), 0.01, 1);
%! assert(bits(pu), bits(p));
%! assert([size(pe), size(pb)], [2 1 2 1]);

%!test
%! % Synthesis then analysis of the Gauss grid gives the coefficients back.
%! m = ricemath.sht.synthesis(coeffs(), 1, 0, 2, 3);
%! assert(size(m), [6 1]);
%! a = ricemath.sht.analysis(m, 0, 2, 3, 1);
%! assert(abs(a - coeffs()) < 1e-12);

%!test
%! % The spin functions: _u value paths have the bits of the plain functions.
%! c = complex([1; 0.25; 0.5; -1], [0.5; -0.125; 0.25; 0.75]);
%! m = ricemath.sht.spin_synthesis(1, c, 1, 1);
%! assert(size(m), [12 1]);
%! [mu, mv] = ricemath.sht.spin_synthesis_u(1, c, 0.01, 1, 1);
%! assert(bits(interleave(mu)), bits(interleave(m)));
%! assert(size(mv), [12 3]);
%! a = ricemath.sht.spin_analysis(1, spin_map(), 1, 1);
%! assert(size(a), [4 1]);
%! [au, av] = ricemath.sht.spin_analysis_u(1, spin_map(), 0.01, 1, 1);
%! assert(bits(interleave(au)), bits(interleave(a)));
%! assert(size(av), [4 3]);
%! zero = ricemath.sht.spin_analysis_refined(1, spin_map(), 1, 1, 0);
%! assert(bits(interleave(zero)), bits(interleave(a)));
%! [one, res, del] = ricemath.sht.spin_analysis_refined(1, spin_map(), 1, 1, 1);
%! assert([size(one), size(res), size(del)], [4 1 12 1 4 1]);

%!test
%! % spin_column has the bits of spin_value for each degree.
%! col = ricemath.sht.spin_column(1, 0, 0.7, 3);
%! assert(size(col), [3 1]);
%! for k = 1:3
%!   one = ricemath.sht.spin_value(1, 0, k, 0.7);
%! assert(bits(col(k)), bits(one));
%! end

%!test
%! % An empty vector is passed to C as a null pointer with length zero. The Rust core
%! % allows no empty slice in these functions, so C answers with its length status.
%! id = 'ricemath:sht:length';
%! check_error(id, @ricemath.sht.power_spectrum, zeros(0, 1), 0);
%! check_error(id, @ricemath.sht.power_spectrum_u, 1, zeros(0, 1), 0);
%! check_error(id, @ricemath.sht.legendre_column, 0, 0.5, 0);

%!test
%! % A single input calls the single export and gives single.
%! out = ricemath.sht.power_spectrum(single(coeffs()), 1);
%! assert(class(out), 'single');
%! assert(class(ricemath.sht.power_spectrum(coeffs(), 1)), 'double');

%!test
%! % One bad length per wrapper throws its identifier.
%! c = coeffs();
%! m = real_map();
%! s = spin_map();
%! two = c(1:2);
%! id = 'ricemath:sht:length';
%! check_error(id, @ricemath.sht.power_spectrum, two, 1);
%! check_error(id, @ricemath.sht.power_spectrum_u, two, 0.01, 1);
%! check_error(id, @ricemath.sht.synthesis_at, two, 1, 0.5, 0.5);
%! check_error(id, @ricemath.sht.synthesis, two, 1, 0, 2, 3);
%! check_error(id, @ricemath.sht.synthesis_u, two, 0.01, 1, 0, 2, 3);
%! check_error(id, @ricemath.sht.analysis, m(1:5), 0, 2, 3, 1);
%! check_error(id, @ricemath.sht.analysis_u, m(1:5), 0.01, 0, 2, 3, 1);
%! check_error(id, @ricemath.sht.rotate, two, 1, 0.1, 0.2, 0.3);
%! check_error(id, @ricemath.sht.rotate_u, two, 0.01, 1, 0.1, 0.2, 0.3);
%! check_error(id, @ricemath.sht.spin_synthesis, 1, two, 1, 1);
%! check_error(id, @ricemath.sht.spin_synthesis_u, 1, two, 0.01, 1, 1);
%! check_error(id, @ricemath.sht.spin_analysis, 1, s(1:11), 1, 1);
%! check_error(id, @ricemath.sht.spin_analysis_u, 1, s(1:11), 0.01, 1, 1);
%! check_error(id, @ricemath.sht.spin_analysis_refined, 1, s(1:11), 1, 1, 1);
%! big = 2^40;
%! id = 'ricemath:sht:overflow';
%! check_error(id, @ricemath.sht.gauss_legendre_rings, big);
%! check_error(id, @ricemath.sht.legendre_column, 0, 0.5, big);
%! check_error(id, @ricemath.sht.ring_weights, 0, big, 1);
%! check_error(id, @ricemath.sht.wigner_d, big, 0.3);
%! check_error(id, @ricemath.sht.spin_column, 1, 0, 0.7, big);
%! check_error(id, @ricemath.sht.equal_area_rings, big);

%!test
%! % A wrong class or a matrix input is an invalid argument.
%! id = 'ricemath:sht:invalid';
%! check_error(id, @ricemath.sht.power_spectrum, int8([1 2 3]), 1);
%! check_error(id, @ricemath.sht.power_spectrum, ones(2, 2), 1);
%! check_error(id, @ricemath.sht.power_spectrum, coeffs(), [1 2]);

%!test
%! % The generator skips only the documented functions and every bound name has a wrapper.
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! skipped = cellfun(@(l) strtok(l, "\t"), strsplit(strtrim(text), "\n"), 'UniformOutput', false);
%! doc = fileread(fullfile(fileparts(fileparts(which('test_shapes'))), '..', 'docs', 'matlab.md'));
%! assert(numel(skipped), 22);
%! for k = 1:numel(skipped)
%!   assert(~isempty(strfind(doc, ['`' skipped{k} '`'])), 'undocumented skip %s', skipped{k});
%! end
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! names = strsplit(strtrim(text), "\n");
%! assert(numel(names), 32);
%! known = ricemath_sht_mex('functions');
%! assert(numel(known), 32);
%! for k = 1:numel(names)
%!   wrapper = fullfile('matlab', 'generated', '+ricemath', '+sht', [names{k} '.m']);
%!   assert(exist(wrapper, 'file'), 2);
%!   assert(any(strcmp(known, names{k})));
%! end
