function test_docs()
    % TEST_DOCS Octave tests that keep docs/matlab.md equal to the example script.
    %
    %   test('test_docs') runs the %!test blocks below. The example script runs with
    %   evalc. Its output must equal the text block after the marker line of the
    %   document, line by line. A change of one line fails the test and names the line.
    %
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('test_docs'))));
%!endfunction
%!function lines = doc_lines()
%!  lines = strsplit(fileread(fullfile(repo_root(), 'docs', 'matlab.md')), "\n");
%!endfunction
%!function block = block_after(lines, start, fence)
%!  % Lines of the first fenced block that starts at or after line start.
%!  first = 0;
%!  for k = start:numel(lines)
%!    if strcmp(lines{k}, fence)
%!      first = k + 1;
%!      break;
%!    end
%!  end
%!  assert(first > 0, 'no block %s after line %d', fence, start);
%!  last = first;
%!  while ~strcmp(lines{last}, '```')
%!    last = last + 1;
%!  end
%!  block = lines(first:last - 1);
%!endfunction
%!function k = marker_line(lines)
%!  k = find(strcmp(lines, '<!-- expected output of matlab/examples/example.m -->'));
%!  assert(numel(k) == 1, 'the marker line must appear once');
%!endfunction

%!test
%! % The output of the example equals the text block after the marker.
%! script = fileread(fullfile(repo_root(), 'matlab', 'examples', 'example.m'));
%! got = strsplit(strtrim(evalc(script)), "\n");
%! lines = doc_lines();
%! k = marker_line(lines);
%! want = block_after(lines, k, '```text');
%! for j = 1:max(numel(got), numel(want))
%!   if j > numel(got) || j > numel(want) || ~strcmp(got{j}, want{j})
%!     error('docs/matlab.md output line %d differs from the example', j);
%!   end
%! end

%!test
%! % The matlab block before the marker equals the script.
%! script = strtrim(fileread(fullfile(repo_root(), 'matlab', 'examples', 'example.m')));
%! lines = doc_lines();
%! k = marker_line(lines);
%! first = k;
%! while ~strcmp(lines{first}, '```matlab')
%!   first = first - 1;
%! end
%! block = block_after(lines, first, '```matlab');
%! assert(strjoin(block, "\n"), script);

%!test
%! % The document has a section for every bound function.
%! gen = fullfile(repo_root(), 'tools', 'matlab', 'gen_mex.py');
%! [status, out] = system(['python3 -I "' gen '" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! assert(numel(names) > 20);
%! text = fileread(fullfile(repo_root(), 'docs', 'matlab.md'));
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['### `' names{k} '`'])), 'missing %s', names{k});
%! end
