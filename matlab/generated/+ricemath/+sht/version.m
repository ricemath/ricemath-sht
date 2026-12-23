function out = version()
%VERSION Returns the version text of the ricemath.sht library.
%
%   out = ricemath.sht.version()
%
%   Outputs:
%     out: character vector, the package version of Cargo.toml.
%
%   Errors: none.
%
%   Copyright (c) 2026 Kevin J. Rice
out = ricemath_sht_call('version');
end
