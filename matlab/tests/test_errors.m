function test_errors()
    % TEST_ERRORS Octave tests of the two output forms for a C status (part 3).
    %
    %   test('test_errors') runs the %!test blocks below. The fixtures hold no row with a
    %   status, so the kinds that the C library gives for an invalid input are used: invalid
    %   (an argument out of range) and length (a buffer of the wrong length). The kinds
    %   overflow, null and internal need a broken caller and cannot be reached from MATLAB.
    %   The generated wrappers have one output each, so the form [r, err] is tested on
    %   the call helper that every wrapper uses.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function check_throws(id, text, fn, varargin)
%!  % The one-output form throws the identifier, and the message holds the text.
%!  try
%!    fn(varargin{:});
%!  catch caught
%!    assert(caught.identifier, id);
%!    assert(~isempty(strfind(caught.message, text)), caught.message);
%!    return;
%!  end
%!  error('no error, wanted %s', id);
%!endfunction

%!test
%! % invalid, one-output form: throws ricemath:sht:invalid with the detail text.
%! check_throws('ricemath:sht:invalid', 'degree: must not be below m', ...
%!              @ricemath.sht.legendre_value, 5, 3, 0.5);

%!test
%! % invalid, two-output form: no throw, r is [], err holds the detail fields.
%! [r, err] = ricemath_sht_call('legendre_value', 5, 3, 0.5);
%! assert(isempty(r) && isnumeric(r));
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid');
%! assert(err.argument, 'degree');
%! assert(err.reason, 'must not be below m');
%! assert(err.message, 'degree: must not be below m');

%!test
%! % invalid on a cosine out of range: the detail names x.
%! [r, err] = ricemath_sht_call('legendre_value', 2, 3, 2);
%! assert(isempty(r));
%! assert([err.status, strcmp(err.argument, 'x')], [1 1]);

%!test
%! % Given an empty out, the one-output form throws with both sizes in each precision.
%! for x = {0.5, single(0.5)}
%!   check_throws('ricemath:sht:length', 'out: length 0, expected 1', ...
%!                @ricemath.sht.legendre_column, 0, x{1}, 0);
%! end

%!test
%! % Given an empty out, the status form keeps both sizes in each precision.
%! for x = {0.5, single(0.5)}
%!   [r, err] = ricemath_sht_call('legendre_column', 0, x{1}, 0);
%!   assert(isempty(r));
%!   assert(err.status, 2);
%!   assert(err.kind_name, 'length');
%!   assert(err.argument, 'out');
%!   assert(err.reason, 'length 0, expected 1');
%!   assert(err.message, 'out: length 0, expected 1');
%! end

%!test
%! % A function with two results: [c, w, err] gives two empty results and the status.
%! [c, w, err] = ricemath_sht_call('gauss_legendre_rings', -1);
%! assert(isempty(c) && isempty(w));
%! assert(err.status, 1);
%! assert(err.argument, 'count');
%! check_throws('ricemath:sht:invalid', 'count: ', @ricemath.sht.gauss_legendre_rings, -1);

%!test
%! % Success in the two-output form: results as in the plain form, err is [].
%! plain = ricemath.sht.legendre_value(2, 3, 0.5);
%! [r, err] = ricemath_sht_call('legendre_value', 2, 3, 0.5);
%! assert(typecast(r, 'uint64'), typecast(plain, 'uint64'));
%! assert(isempty(err) && isnumeric(err));
%! [c, w, err] = ricemath_sht_call('gauss_legendre_rings', 3);
%! [c1, w1] = ricemath.sht.gauss_legendre_rings(3);
%! assert(typecast([c; w], 'uint64'), typecast([c1; w1], 'uint64'));
%! assert(isempty(err));

%!test
%! % A grid kind that does not exist is a status, not an exception, in the err form.
%! [c, w, err] = ricemath_sht_call('ring_weights', 9, 4, 1);
%! assert(isempty(c) && isempty(w));
%! assert([err.status, strcmp(err.argument, 'grid')], [1 1]);

%!test
%! % An error that is no C status (unknown name) still throws in the err form.
%! threw = false;
%! try
%!   [r, err] = ricemath_sht_call('no_such_function', 1);
%! catch
%!   threw = true;
%! end
%! assert(threw);
