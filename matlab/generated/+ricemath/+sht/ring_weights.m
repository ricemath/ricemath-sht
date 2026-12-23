function [cosines, weights] = ring_weights(rings_kind, rings_count, rings_longitudes)
%RING_WEIGHTS Writes ring cosines and quadrature weights for the selected family.
%
%   [cosines, weights] = ricemath.sht.ring_weights(rings_kind, rings_count, rings_longitudes)
%
%   Inputs:
%     rings_kind: integer scalar, unit count
%     rings_count: nonnegative integer scalar, unit count
%     rings_longitudes: nonnegative integer scalar, unit count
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
[cosines, weights] = ricemath_sht_call('ring_weights', rings_kind, rings_count, rings_longitudes);
end
