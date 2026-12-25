function out = bin_spectrum(c, edges)
%BIN_SPECTRUM Averages a spectrum over the degree edges.
%
%   out = ricemath.sht.bin_spectrum(c, edges)
%
%   Inputs:
%     c: real vector (may be empty), unit sample units
%     edges: vector of nonnegative integers (may be empty), unit sample units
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
out = ricemath_sht_call('bin_spectrum', c, edges);
end
