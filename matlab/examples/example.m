% EXAMPLE Typical calls of ricemath-sht from Octave or MATLAB, and one error.
%
%   Run it with: addpath('matlab/src', 'matlab/generated', 'target/matlab');
%   then: source('matlab/examples/example.m') in Octave, or run it in MATLAB.
%
%   Copyright (c) 2026 Kevin J. Rice
[z, w] = ricemath.sht.gauss_legendre_rings(2);
fprintf('rings: z = %.12g %.12g, w = %.12g %.12g\n', z, w);
fprintf('legendre_value(0, 1, 0.5) = %.12g\n', ricemath.sht.legendre_value(0, 1, 0.5));
fprintf('coefficient_index(3, 2, 1) = %.12g\n', ricemath.sht.coefficient_index(3, 2, 1));
d = ricemath.sht.wigner_d(1, 0.5);
fprintf('wigner_d(1, 0.5), centre element = %.12g\n', d(5));
[value, err] = ricemath_sht_call('legendre_value', 5, 3, 0.5);
fprintf('error: empty = %d, status = %d, kind = %s, message = %s\n', ...
        isempty(value), err.status, err.kind_name, err.message);
