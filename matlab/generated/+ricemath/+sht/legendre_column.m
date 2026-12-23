function out = legendre_column(m, cosine, len)
%LEGENDRE_COLUMN Writes degrees m through m + out.len - 1. Input cosine is dimensionless.
%
%   out = ricemath.sht.legendre_column(m, cosine, len)
%
%   Inputs:
%     m: nonnegative integer scalar, unit count
%     cosine: real scalar, unit dimensionless
%     len: nonnegative integer scalar, unit count
%   A single input calls the single-precision export and gives single.
%
%   Outputs:
%     out: column vector
%
%   Errors:
%     ricemath:sht:<kind> with the C detail text; kind is one of
%     invalid, length, overflow, null, internal.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('legendre_column', m, cosine, len);
end
