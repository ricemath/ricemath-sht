//! debug
use ricemath_sht::*;
#[test] fn d() {
 let c=|a:f64,b:f64|Complex::new(a,b);
 let coef=[c(0.5,0.0),c(0.7,0.0),c(0.2,0.4)];
 let mut m=[0.0;6];
 println!("{:?}", synthesis(&coef,1,Grid{rings:Rings::GaussLegendre(2),longitudes:3},&mut m,&mut [0.0;32]));
 println!("{:?}", synthesis(&coef,1,Grid{rings:Rings::GaussLegendre(2),longitudes:3},&mut m,&mut [0.0;100]));
 let mut o=[0.0;3];
 println!("{:?}", apodised_cap_spectrum(0.9,0.2,2,&mut [0.0;128],&mut o));
}
