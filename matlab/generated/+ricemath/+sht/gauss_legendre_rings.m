function [cosines, weights] = gauss_legendre_rings(count)
%GAUSS_LEGENDRE_RINGS Writes ring cosines and quadrature weights. Both buffers have the same length.
%
%   [cosines, weights] = ricemath.sht.gauss_legendre_rings(count)
%
%   Inputs:
%     count: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     cosines: column vector
%     weights: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
[cosines, weights] = ricemath_sht_call('gauss_legendre_rings', count);
end
