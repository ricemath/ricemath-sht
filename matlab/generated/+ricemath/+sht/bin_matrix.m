function out = bin_matrix(m, top, edges)
%BIN_MATRIX Bins a coupling matrix by the degree edges.
%
%   out = ricemath.sht.bin_matrix(m, top, edges)
%
%   Inputs:
%     m: real vector (may be empty), unit sample units
%     top: nonnegative integer scalar, unit count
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
out = ricemath_sht_call('bin_matrix', m, top, edges);
end
