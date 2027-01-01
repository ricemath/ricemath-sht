function test_new_functions()
    % TEST_NEW_FUNCTIONS Wigner, mask, vector and coverage tests of the added wrappers.
    %
    %   test('test_new_functions') runs the %!test blocks below. The Wigner and mask values come
    %   from the fixture files in tests/fixtures, read in place; no value is typed here.
    %   The coverage test reads capi/include/ricemath_sht.h and names each export that has no
    %   wrapper file.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function rows = fixture_rows(file, kind)
%!  % The rows of one kind of a fixture file, as cells of tab fields.
%!  here = fileparts(which('ricemath_sht_call'));
%!  text = strsplit(fileread(fullfile(here, '..', '..', 'tests', 'fixtures', file)), "\n");
%!  rows = {};
%!  for k = 1:numel(text)
%!    f = strsplit(text{k}, "\t", 'CollapseDelimiters', false);
%!    if numel(f) >= 4 && strcmp(f{1}, kind)
%!      rows{end + 1} = f;
%!    end
%!  end
%!endfunction
%!function v = numbers(text)
%!  v = cellfun(@str2double, strsplit(text, ';'));
%!endfunction
%!function v = list(text)
%!  v = cellfun(@str2double, strsplit(text, ','))(:);
%!endfunction
%!function names = header_names()
%!  % The C names (no prefix) of the double-precision exports of the header.
%!  here = fileparts(which('ricemath_sht_call'));
%!  text = fileread(fullfile(here, '..', '..', 'capi', 'include', 'ricemath_sht.h'));
%!  tok = regexp(text, 'int32_t rm_sht_(\w+)\(rm_sht_\w+_args args', 'tokens');
%!  names = cellfun(@(t) t{1}, tok, 'UniformOutput', false);
%!  names = names(cellfun(@isempty, regexp(names, '_(f32|ratio|i64)$')));
%!endfunction
%!function names = folder_names()
%!  here = fileparts(which('ricemath_sht_call'));
%!  files = dir(fullfile(here, '..', 'generated', '+ricemath', '+sht', '*.m'));
%!  names = cellfun(@(n) n(1:end - 2), {files.name}, 'UniformOutput', false);
%!endfunction
%!function gone = missing(names, have)
%!  % The header names that the folder does not have. No exception list: each export is bound.
%!  gone = names(~ismember(names, have));
%!endfunction

%!test
%! % Given the exact Wigner rows, when wigner_3j runs, then each value is within 1e-14.
%! rows = fixture_rows('wigner.tsv', 'w3j_exact');
%! assert(numel(rows) > 150);
%! for k = 1:numel(rows)
%!   a = numbers(rows{k}{2});
%!   frac = strsplit(rows{k}{4}(2:end), '/');
%!   want = sqrt(str2double(frac{1}) / str2double(frac{2}));
%!   if rows{k}{4}(1) == '-'
%!     want = -want;
%!   end
%!   got = ricemath.sht.wigner_3j(a(1), a(2), a(3), a(4), a(5), a(6));
%!   assert(abs(got - want) <= 1e-14, rows{k}{2});
%! end

%!test
%! % Given the big, Clebsch-Gordan and Gaunt rows, when each function runs, then it matches.
%! rows = fixture_rows('wigner.tsv', 'w3j_big');
%! for k = 1:numel(rows)
%!   a = numbers(rows{k}{2});
%!   got = ricemath.sht.wigner_3j(a(1), a(2), a(3), a(4), a(5), a(6));
%!   assert(abs(got - str2double(rows{k}{4})) <= 1e-14);
%! end
%! rows = fixture_rows('wigner.tsv', 'cg');
%! for k = 1:numel(rows)
%!   a = numbers(rows{k}{2});
%!   got = ricemath.sht.clebsch_gordan(a(1), a(2), a(3), a(4), a(5), a(6));
%!   assert(abs(got - str2double(rows{k}{4})) <= 1e-14);
%! end
%! rows = fixture_rows('wigner.tsv', 'gaunt');
%! for k = 1:numel(rows)
%!   a = numbers(rows{k}{2});
%!   got = ricemath.sht.gaunt(a(1), a(2), a(3), a(4), a(5), a(6));
%!   assert(abs(got - str2double(rows{k}{4})) <= 1e-14);
%! end

%!test
%! % Given the family rows, when wigner_3j_range and wigner_3j_all run, then they match.
%! rows = fixture_rows('wigner.tsv', 'w3j_all');
%! assert(~isempty(rows));
%! for k = 1:numel(rows)
%!   a = numbers(rows{k}{2});
%!   want = list(rows{k}{4});
%!   range = ricemath.sht.wigner_3j_range(a(1), a(2), a(3), a(4));
%!   assert(range(2), numel(want));
%!   [out, first] = ricemath.sht.wigner_3j_all(a(1), a(2), a(3), a(4));
%!   assert(first, range(1));
%!   assert(max(abs(out - want)) <= 1e-14);
%! end

%!test
%! % Given an invalid input, when a new function runs, then the error has the invalid id.
%! ids = {};
%! calls = {@() ricemath.sht.wigner_3j(2000, 1, 1, 0, 0, 0), ...
%!          @() ricemath.sht.mask_coupling([], 3), ...
%!          @() ricemath.sht.bin_spectrum([1; 2; 3], [0, 5]), ...
%!          @() ricemath.sht.laplacian(complex(1, 0), 3, 1), ...
%!          @() ricemath.sht.wigner_3j(1.5, 1, 1, 0, 0, 0)};
%! for k = 1:numel(calls)
%!   try
%!     calls{k}();
%!     ids{k} = 'none';
%!   catch caught
%!     ids{k} = caught.identifier;
%!   end
%! end
%! assert(all(strncmp(ids, 'ricemath:sht:', 13)), strjoin(ids, ' '));
%! assert(strcmp(ids{1}, 'ricemath:sht:invalid'));
%! assert(strcmp(ids{5}, 'ricemath:sht:invalid'));

%!test
%! % Given the mask rows, when mask_coupling runs, then the matrix matches the fixture.
%! rows = fixture_rows('masked.tsv', 'mask_m');
%! assert(~isempty(rows));
%! for k = 1:numel(rows)
%!   parts = strsplit(rows{k}{2}, ';');
%!   top = str2double(parts{1});
%!   got = ricemath.sht.mask_coupling(list(parts{2}), top);
%!   assert(max(abs(got - list(rows{k}{4}))) <= 1e-12);
%! end

%!test
%! % Given the solve rows, when decouple runs, then the sky spectrum matches the fixture.
%! rows = fixture_rows('masked.tsv', 'mask_solve');
%! assert(~isempty(rows));
%! for k = 1:numel(rows)
%!   parts = strsplit(rows{k}{2}, ';');
%!   got = ricemath.sht.decouple(list(parts{2}), str2double(parts{1}), list(parts{3}));
%!   assert(max(abs(got - list(rows{k}{4}))) <= 1e-10);
%! end

%!test
%! % Given the header, when the folder has every export, then the coverage list is empty.
%! assert(numel(header_names()) > 40);
%! assert(isempty(missing(header_names(), folder_names())));

%!test
%! % Given a copy of the folder without wigner_3j, when coverage runs, then it names wigner_3j.
%! have = folder_names();
%! have = have(~strcmp(have, 'wigner_3j'));
%! assert(missing(header_names(), have), {'wigner_3j'});

%!test
%! % Given a zero wind on 12 pixels, when divergence and vertical_curl run,
%! % then each gives (top+1)(top+2)/2 coefficients.
%! wind = zeros(12, 1);
%! d = ricemath.sht.divergence(wind, wind, 1, 1, 1, 0);
%! c = ricemath.sht.vertical_curl(wind, wind, 1, 1, 1, 0);
%! assert(numel(d), 3);
%! assert(numel(c), 3);
%! assert(all(d == 0));
