package Replay;

use strict;
use warnings;
use Carp                qw(croak);
use Math::RiceMath::Sht qw(
    legendre_column legendre_value gauss_legendre_rings polar wigner_d rotate
    power_spectrum spin_value equal_area_rings ring_weights synthesis_at
);

our $VERSION = '0.0.0';

# Bit helpers: a double is 16 hex digits, a float is 8 hex digits.
sub bits_to_double { my ($hex)   = @_; return unpack q{d>}, pack q{H16}, $hex }
sub double_to_bits { my ($value) = @_; return sprintf '%016x', unpack 'Q<', pack 'd<', $value }
sub bits_to_float  { my ($hex)   = @_; return unpack q{f>}, pack q{H8}, $hex }
sub float_to_bits  { my ($value) = @_; return sprintf '%08x', unpack 'L<', pack 'f<', $value }

# One decoded item: [kind, value]. kind is i (integer), t (text), f (double) or n (slice).
sub decode_list {
    my ($text) = @_;
    return [] if $text eq q{-};
    my @token = split /,/x, $text;
    my @item;
    while (@token) {
        my $token = shift @token;
        my $kind  = substr $token, 0, 1;
        my $rest  = substr $token, 1;
        if ( $kind eq q{i} && $rest =~ /\A-?\d+\z/x ) { push @item, [ i => $rest + 0 ]; next }
        if ( $kind eq q{t} && $rest =~ /\A(?:[0-9a-f]{2})*\z/x ) {
            push @item, [ t => pack q{H*}, $rest ];
            next;
        }
        if ( $kind eq q{n} && $rest =~ /\A\d+\z/x ) {
            my @value = map { bits_to_double( shift @token ) } 1 .. $rest;
            push @item, [ n => \@value ];
            next;
        }
        croak "bad list item $token" if $token !~ /\A[0-9a-f]{16}\z/x;
        push @item, [ f => bits_to_double($token) ];
    }
    return \@item;
}

sub encode_doubles {
    my (@value) = @_;
    return @value ? join q{,}, map { double_to_bits($_) } @value : q{-};
}

# The value of each item, with the slice as an array ref.
sub values_of {
    my ($item) = @_;
    return map { $_->[1] } @{$item};
}

my %RING_KIND = ( clenshaw_curtis => 1, fejer => 2, driscoll_healy => 3 );

# The table: function name => the public sub, the positions of the integer arguments
# (in the decoded list) and a code ref that makes the call and gives the result values.
my %TABLE = (
    gauss_legendre_rings => {
        sub  => \&gauss_legendre_rings,
        ints => [0],
        call => sub {
            my ( $n, @rest ) = @_;
            my @z = (0) x $n;
            my @w = (0) x $n;
            gauss_legendre_rings( \@z, \@w );
            return ( @z, @w );
        },
    },
    legendre_column => {
        sub  => \&legendre_column,
        ints => [ 0, 1 ],
        call => sub {
            my ( $m, $top, $x ) = @_;
            my $len = $top + 1 > $m ? $top + 1 - $m : 0;
            my @out = (0) x $len;
            legendre_column( $m, $x, \@out );
            return @out;
        },
    },
    legendre_value => {
        sub  => \&legendre_value,
        ints => [ 0, 1 ],
        call => sub {
            my ( $m, $degree, $x ) = @_;
            my @out = (0);
            legendre_value( $m, $degree, $x, \@out );
            return @out;
        },
    },
    ring_weights => {
        sub  => \&ring_weights,
        ints => [1],
        call => sub {
            my ( $kind, $n ) = @_;
            my $code = $RING_KIND{$kind} // croak "unknown ring kind $kind";
            my @z    = (0) x $n;
            my @w    = (0) x $n;
            ring_weights( [ $code, $n, 0 ], \@z, \@w );
            return @w;
        },
    },
    synthesis_at => {
        sub  => \&synthesis_at,
        ints => [0],
        call => sub {
            my ( $top, $phi, $x, $flat ) = @_;
            return synthesis_at( $flat, $top, $phi, $x );
        },
    },
    power_spectrum => {
        sub  => \&power_spectrum,
        ints => [0],
        call => sub {
            my ( $top, $flat ) = @_;
            my @out = (0) x ( $top + 1 );
            power_spectrum( $flat, $top, \@out );
            return @out;
        },
    },
    rotate => {
        sub  => \&rotate,
        ints => [0],
        call => sub {
            my ( $top, $alpha, $beta, $gamma, $flat ) = @_;
            my @coefficients = @{$flat};
            my @scratch      = (0) x ( ( 2 * $top + 1 )**2 + 2 * ( $top + 1 ) );
            rotate( \@coefficients, $top, $alpha, $beta, $gamma, \@scratch );
            return @coefficients;
        },
    },
    wigner_d => {
        sub  => \&wigner_d,
        ints => [0],
        call => sub {
            my ( $l, $beta ) = @_;
            my @out = (0) x ( ( 2 * $l + 1 )**2 );
            wigner_d( $l, $beta, \@out );
            return @out;
        },
    },
    spin_value => {
        sub  => \&spin_value,
        ints => [ 0, 1, 2 ],
        call => sub {
            my ( $spin, $m, $degree, $theta ) = @_;
            return spin_value( $spin, $m, $degree, $theta );
        },
    },
    equal_area_rings => {
        sub  => \&equal_area_rings,
        ints => [0],
        call => sub {
            my ($n) = @_;
            my @out = (0) x ( $n > 0 ? 3 * ( 4 * $n - 1 ) : 0 );
            equal_area_rings( $n, \@out );
            return @out;
        },
    },
    polar => {
        sub  => \&polar,
        ints => [],
        call => sub {
            my @v = ( @_, 0, 0, 0, 0, 0 );
            my $p = polar( [ @v[ 0, 1 ] ], [ @v[ 2, 3, 4 ] ] );
            return @{$p}{qw(amplitude amplitude_std_dev phase phase_std_dev)};
        },
    },
);

sub functions { my @name = sort keys %TABLE; return @name }

# Reads the file. Gives { rows => [ {...} ], end => N } and dies on a bad line.
sub read_results {
    my ($path) = @_;
    open my $fh, q{<}, $path or croak "cannot read $path: $!";
    my @line = <$fh>;
    close $fh or croak "cannot close $path: $!";
    my ( @row, $end );
    for my $line (@line) {
        chomp $line;
        my @f = split /\t/x, $line, -1;
        if ( $f[0] eq 'R' ) {
            croak "bad R line: $line" if @f != 8;
            my %row;
            @row{qw(tag type number case args results status detail)} = @f;
            ( $row{name} ) = split /:/x, $row{case};
            push @row, \%row;
        }
        elsif ( $f[0] eq 'END' ) { $end = $f[1] }
        else                     { croak "bad line: $line" }
    }
    return { rows => \@row, end => $end };
}

# Replays one row through the public sub: gives { results, status, detail } (all text).
sub replay_row {
    my ($row) = @_;
    my $entry = $TABLE{ $row->{name} } or croak "no public sub for $row->{name}";
    my $item  = decode_list( $row->{args} );
    my @args  = values_of($item);
    for my $at ( @{ $entry->{ints} } ) {
        croak "argument $at of $row->{case} is not an integer" if $item->[$at][0] ne 'i';
    }
    my @got;
    my $ok = eval { @got = $entry->{call}->(@args); 1 };
    if ($ok) { return { results => encode_doubles(@got), status => 0, detail => q{-} } }
    my $err = $@;
    croak "$row->{case}: not a library error: $err" if !( ref $err && $err->can('status') );
    my $field = $err->field;
    return {
        results => q{-},
        status  => $err->status,
        detail  => ( defined $field && length $field ) ? 'argument' : q{-},
    };
}

1;

__END__

=head1 NAME

Replay - helpers of the fixture replay test 10-replay.t

=head1 DESCRIPTION

Reads the fixture results file of the Rust core, decodes the bits of each argument,
calls the public subs of Math::RiceMath::Sht and gives status, result bits and detail field.

=cut
