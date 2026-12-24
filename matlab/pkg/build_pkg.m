function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Builds the Octave package archive of ricemath-sht.
    %
    %   tarball = build_pkg(out_dir, mex_file)
    %
    %   Inputs:
    %     out_dir: character vector, an existing folder. The staging folder and the
    %              archive are written here. Nothing is written into the source tree.
    %     mex_file: character vector, the path of the built MEX file.
    %
    %   Outputs:
    %     tarball: path of ricemath-sht-<version>.tar.gz in out_dir.
    %
    %   Errors: ricemath:pkg:missing when an input file or folder does not exist.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    if ~exist(out_dir, 'dir') || ~exist(mex_file, 'file')
        error('ricemath:pkg:missing', 'out_dir or mex_file does not exist');
    end
    version = read_version(fullfile(here, 'DESCRIPTION'));
    stage_name = ['ricemath-sht-' version];
    stage = fullfile(out_dir, stage_name);
    if exist(stage, 'dir')
        confirm_recursive_rmdir(false, 'local');
        rmdir(stage, 's');
    end
    inst = fullfile(stage, 'inst');
    mkdir(stage);
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    write_index(fullfile(stage, 'INDEX'), root);
    tarball = fullfile(out_dir, [stage_name '.tar.gz']);
    tar_name = fullfile(out_dir, [stage_name '.tar']);
    tar(tar_name, stage_name, out_dir);
    gzip(tar_name);
    delete(tar_name);
end

function version = read_version(path)
    text = fileread(path);
    tok = regexp(text, 'Version:\s*(\S+)', 'tokens', 'once');
    version = tok{1};
end

function write_index(path, root)
    gen = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, out] = system(['python3 -I "' gen '" --list']);
    if status ~= 0
        error('ricemath:pkg:missing', 'gen_mex.py --list failed');
    end
    names = strsplit(strtrim(out), "\n");
    fid = fopen(path, 'w');
    fprintf(fid, 'ricemath-sht\nSpherical harmonic transforms\n');
    fprintf(fid, 'ricemath.sht\n');
    fprintf(fid, '  %s\n', names{:});
    fclose(fid);
end
