fn main() {
    adder::add_u8_wrapping(10, 234);
}

mod adder {
    pub fn add_u8_checked(a: u8, b: u8) -> Option<u8> {
        let mut sum = 0u8;
        let mut carry = 0u8;
 
        for i in 0..8 {
            let x = (a >> i) & 1;
            let y = (b >> i) & 1;
            sum |= (x ^ y ^ carry) << i;
            carry = (x & y) | (carry & (x ^ y));
        }

        if carry == 1 {
            None
        }
        else {
            Some(sum)
        }
    }

    pub fn add_u8_wrapping(a: u8, b: u8) -> u8 {
        let mut sum = 0u8;
        let mut carry = 0u8;
 
        for i in 0..8 {
            let x = (a >> i) & 1;
            let y = (b >> i) & 1;
            sum |= (x ^ y ^ carry) << i;
            carry = (x & y) | (carry & (x ^ y));
        }

        sum
    }

    pub fn add_u8_saturating(a: u8, b: u8) -> u8 {
        let mut sum = 0u8;
        let mut carry = 0u8;
 
        for i in 0..8 {
            let x = (a >> i) & 1;
            let y = (b >> i) & 1;
            sum |= (x ^ y ^ carry) << i;
            carry = (x & y) | (carry & (x ^ y));
        }

        if carry == 1 {
            u8::MAX
        }
        else {
            sum
        }
    }
}

#[test]
fn unsigned_overflow_modes() {
    assert_eq!(adder::add_u8_checked(255, 1), None);
    assert_eq!(adder::add_u8_wrapping(255, 1), 0);
    assert_eq!(adder::add_u8_saturating(255, 1), 255);

    assert_eq!(adder::add_u8_checked(10, 20), Some(30));
    assert_eq!(adder::add_u8_wrapping(10, 20), 30);
    assert_eq!(adder::add_u8_saturating(10, 20), 30);
}