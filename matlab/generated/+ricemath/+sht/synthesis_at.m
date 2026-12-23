function out = synthesis_at(coefficients, top, longitude, cosine)
%SYNTHESIS_AT Returns one real map sample. Longitude is in radians. Cosine is dimensionless.
%
%   out = ricemath.sht.synthesis_at(coefficients, top, longitude, cosine)
%
%   Inputs:
%     coefficients: complex vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
%     longitude: real scalar, unit radians
%     cosine: real scalar, unit dimensionless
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
out = ricemath_sht_call('synthesis_at', coefficients, top, longitude, cosine);
end
