package Math::RiceMath::Sht::FFI;

use strict;
use warnings;
use Carp           qw(croak);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Record;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Sht::Error;

our $VERSION = '0.1.0';

my $ERR = 'Math::RiceMath::Sht::Error';
my $PKG = 'Math::RiceMath::Sht::FFI::Rec';

sub library_path {
    my @tried;
    my $env = $ENV{RICEMATH_SHT_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        push @tried, "RICEMATH_SHT_LIB=$env";
    }
    else {
        push @tried, 'RICEMATH_SHT_LIB (not set)';
    }
    my $root = abs_path( File::Spec->catdir( dirname(__FILE__), ('..') x 5 ) );
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $file = File::Spec->catfile( $root, 'target', 'release', "libricemath_sht_capi.$ext" );
    return $file if -f $file;
    push @tried, $file;
    return
        "${ERR}::LibraryNotFound"
        ->throw( message => 'C library not found; tried ' . join( ' and ', @tried ), );
}

my $ffi;
my %function;
my $detail_ready;

sub _define {
    my ( $name, @layout ) = @_;
    my $class = "${PKG}::$name";
    ## no critic (ProhibitStringyEval) -- record_layout_1 reads the calling package
    my $ok = eval "package $class; FFI::Platypus::Record::record_layout_1(\$ffi, \@layout); 1";
    croak "record $name: $@" if !$ok;
    $ffi->type( "record($class)" => $name );
    return $class;
}

sub _ffi {
    return $ffi if $ffi;
    my $lib = library_path();
    $ffi = FFI::Platypus->new( api => 2, lib => [$lib] );
    return $ffi;
}

sub _detail_class {
    _ffi();
    if ( !$detail_ready ) {
        _define(
            'detail',
            sint32        => 'kind',
            'string(32)'  => 'argument',
            'string(128)' => 'reason'
        );
        $detail_ready = 1;
    }
    return "${PKG}::detail";
}

# kind => [ perl pack format or undef, layout builder ]
sub _layout {
    my ( $type, $name, $kind ) = @_;
    return ( size_t  => $name ) if $kind eq 'size';
    return ( ssize_t => $name ) if $kind eq 'ssize';
    return ( $type   => $name ) if $kind eq 'real';
    return ( sint32  => $name ) if $kind eq 'int';
    return ( sint32  => "${name}_kind", size_t => "${name}_count", size_t => "${name}_longitudes" )
        if $kind eq 'grid';
    return ( $type => "${name}_re", $type => "${name}_im" ) if $kind eq 'cx';
    return ( $type => "${name}_re", $type => "${name}_im", $type => "${name}_cov" )
        if $kind eq 'cv';
    return ( opaque => "${name}_ptr", size_t => "${name}_len" );
}

sub _function {
    my ( $cname, $type, $spec ) = @_;
    return $function{$cname} if $function{$cname};
    _ffi();
    my $detail = _detail_class();
    my @layout = map { _layout( $type, @{$_} ) } @{$spec};
    my $class  = _define( $cname, @layout );
    my $code   = $ffi->function( $cname => [ $cname, 'record(' . $detail . ')*' ] => 'sint32' );
    $function{$cname} = [ $class, $code ];
    return $function{$cname};
}

# Elements per C item and the number of Perl numbers per item.
my %WIDTH = (
    ir  => 1,
    or  => 1,
    os  => 1,
    is  => 1,
    ow  => 1,
    ic  => 2,
    oc  => 2,
    icv => 3,
    ocv => 3,
    op  => 4
);

# The scalar struct kinds: the names of the C fields.
my %PART = (
    cx   => [qw(re im)],
    cv   => [qw(re im cov)],
    grid => [qw(kind count longitudes)],
);

sub _buffer {
    my ( $name, $kind, $fmt, $value, $keep ) = @_;
    my $width = $WIDTH{$kind};
    croak "argument $name: array reference expected"           if ref $value ne 'ARRAY';
    croak "argument $name: count must be a multiple of $width" if @{$value} % $width;
    $fmt = 'J' if $kind eq 'os' || $kind eq 'is';
    $fmt = 'd' if $kind eq 'ow';
    my $bytes = pack "${fmt}*", @{$value};
    push @{$keep}, \$bytes;
    my ( $ptr, $size ) = scalar_to_buffer($bytes);
    return ( $ptr, @{$value} / $width, \$bytes, $fmt );
}

sub _text {
    my ($text) = @_;
    $text =~ s{[\s\0]+\z}{}x;
    return $text;
}

# call(C name, 'double' | 'float', [ [name, kind], ... ], \@values) -> hash of buffers.
sub call {
    my ( $cname, $type, $spec, $values ) = @_;
    my $fmt = $type eq 'float' ? 'f' : 'd';
    my ( $class, $code ) = @{ _function( $cname, $type, $spec ) };
    my ( %field, @out, @keep );
    for my $i ( 0 .. $#{$spec} ) {
        my ( $name, $kind ) = @{ $spec->[$i] };
        my $value = $values->[$i];
        if ( exists $WIDTH{$kind} ) {
            my ( $ptr, $len, $ref, $pack ) = _buffer( $name, $kind, $fmt, $value, \@keep );
            @field{ "${name}_ptr", "${name}_len" } = ( $ptr, $len );
            push @out, [ $value, $ref, $pack ] if $kind =~ /^o/x;
        }
        elsif ( exists $PART{$kind} ) {
            my @part = @{ $PART{$kind} };
            croak "argument $name: array reference expected" if ref $value ne 'ARRAY';
            @field{ map {"${name}_$_"} @part } = map { $_ // 0 } @{$value}[ 0 .. $#part ];
        }
        else {
            $field{$name} = $value;
        }
    }
    my $detail = ( _detail_class() )->new();
    my $status = $code->( $class->new(%field), $detail );
    if ($status) {
        $ERR->class_for_status($status)->throw(
            status => $status,
            kind   => $detail->kind,
            field  => _text( $detail->argument ),
            reason => _text( $detail->reason ),
        );
    }
    for my $pair (@out) {
        @{ $pair->[0] } = unpack "$pair->[2]*", ${ $pair->[1] };
    }
    return 1;
}

1;

__END__

=head1 NAME

Math::RiceMath::Sht::FFI - internal FFI::Platypus plumbing of Math::RiceMath::Sht

=head1 DESCRIPTION

This module is internal. Do not use it directly.
It finds the C library, builds one flat record for each C argument struct
(the byte layout equals the nested C struct) and calls a C function.

=head1 FUNCTIONS

=head2 library_path

Gives the path of the C library. The environment variable C<RICEMATH_SHT_LIB>
has the first place. Else the file C<target/release/libricemath_sht_capi.so>
(C<.dylib> on macOS) under the repository root is used.
When both are missing the function throws C<Math::RiceMath::Sht::Error::LibraryNotFound>.

=head2 call

Calls one C function with its argument spec and values.
It throws the error class of a non-zero C status.

=head1 LICENSE

MIT OR Apache-2.0

=cut
