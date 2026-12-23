function test_part1()
%TEST_PART1 Octave tests of the MEX gateway and the generated wrappers (part 1).
%
%   test('test_part1') runs the %!test blocks below. The expected bits come from the
%   results file of the Rust core (RICEMATH_SHT_RESULTS), written by the example
%   fixture_results of the wasm crate: one Rust run, no typed value.
%
%   Copyright (c) 2026 Kevin J. Rice
end

%!function row = rust_row(name)
%!  % First f64 result line of a function with status 0: struct with args and results.
%!  path = getenv('RICEMATH_SHT_RESULTS');
%!  assert(~isempty(path), 'RICEMATH_SHT_RESULTS is not set');
%!  lines = strsplit(fileread(path), "\n");
%!  row = [];
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) == 8 && strcmp(f{1}, 'R') && strcmp(f{2}, 'f64') ...
%!        && strncmp(f{4}, [name ':'], numel(name) + 1) && strcmp(f{7}, '0')
%!      row.args = cellfun(@hex_value, strsplit(f{5}, ','));
%!      row.bits = cellfun(@hex_bits, strsplit(f{6}, ','));
%!      return;
%!    end
%!  end
%!  error('no result line for %s', name);
%!endfunction
%!function v = hex_value(text)
%!  if text(1) == 'i'
%!    v = str2double(text(2:end));
%!  else
%!    v = typecast(uint64(hex2dec(text(1:8))) * uint64(2^32) + uint64(hex2dec(text(9:16))), 'double');
%!  end
%!endfunction
%!function b = hex_bits(text)
%!  b = uint64(hex2dec(text(1:8))) * uint64(2^32) + uint64(hex2dec(text(9:16)));
%!endfunction

%!test
%! % legendre_value: bits of the Rust core.
%! row = rust_row('legendre_value');
%! out = ricemath.sht.legendre_value(row.args(1), row.args(2), row.args(3));
%! assert(typecast(out, 'uint64'), row.bits(1));

%!test
%! % spin_value: bits of the Rust core.
%! row = rust_row('spin_value');
%! out = ricemath.sht.spin_value(row.args(1), row.args(2), row.args(3), row.args(4));
%! assert(typecast(out, 'uint64'), row.bits(1));

%!test
%! % polar: struct with the C field names and the Rust bits.
%! row = rust_row('polar');
%! a = num2cell(row.args);
%! out = ricemath.sht.polar(a{:});
%! got = [out.amplitude, out.amplitude_std_dev, out.phase, out.phase_std_dev];
%! assert(typecast(got, 'uint64'), row.bits);

%!test
%! % Broadcast keeps the shape of the array input.
%! x = [0.1 0.2 0.3; 0.4 0.5 0.6];
%! out = ricemath.sht.legendre_value(2, 3, x);
%! assert(size(out), [2 3]);
%! assert(out(2, 3), ricemath.sht.legendre_value(2, 3, 0.6));
%! assert(size(ricemath.sht.legendre_value([1 2 3]', 4, 0.5)), [3 1]);

%!test
%! % Single input calls the f32 export and gives single.
%! out = ricemath.sht.legendre_value(2, 3, single(0.5));
%! assert(class(out), 'single');
%! assert(class(ricemath.sht.legendre_value(2, 3, 0.5)), 'double');

%!test
%! % The C status gives ricemath:sht:invalid with the detail text.
%! try
%!   ricemath.sht.grid_scratch_len(9, 4, 4, 2);
%!   error('no error');
%! catch err
%!   assert(err.identifier, 'ricemath:sht:invalid');
%!   assert(~isempty(strfind(err.message, 'grid')));
%! end

%!test
%! % A fractional count is rejected by the gateway.
%! assert(ricemath.sht.equal_area_pixels(2), 48);
%! try
%!   ricemath.sht.equal_area_pixels(1.5);
%!   error('no error');
%! catch err
%!   assert(err.identifier, 'ricemath:sht:invalid');
%! end

%!test
%! % The version equals the package version of Cargo.toml.
%! text = fileread(fullfile(pwd(), 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'lineanchors', 'once');
%! assert(ricemath.sht.version(), tok{1});

%!test
%! % Every name of gen_mex.py --list has a wrapper and a gateway entry.
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! known = ricemath_sht_mex('functions');
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   assert(exist(fullfile('matlab', 'generated', '+ricemath', '+sht', [names{k} '.m']), 'file'), 2);
%!   assert(any(strcmp(known, names{k})));
%! end
