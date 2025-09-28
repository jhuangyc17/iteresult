pub trait IteratorResultExt<T, E> {
  /// Transform each `Ok` value with `f`, and convert each `Err` value to the
  /// error type of `f`.
  fn try_map_ok<F, T2, E2>(self, f: F) -> impl Iterator<Item = Result<T2, E2>>
  where
    Self: Sized,
    F: FnMut(T) -> Result<T2, E2>,
    E2: From<E>;
}

impl<I, T, E> IteratorResultExt<T, E> for I
where
  I: Iterator<Item = Result<T, E>>,
{
  fn try_map_ok<F, T2, E2>(self, f: F) -> impl Iterator<Item = Result<T2, E2>>
  where
    Self: Sized,
    F: FnMut(T) -> Result<T2, E2>,
    E2: From<E>,
  {
    let mut f = f;
    self.map(move |r: Result<T, E>| match r {
      Ok(t) => f(t),
      Err(e) => Err(E2::from(e)),
    })
  }
}

#[cfg(test)]
mod test {
  use super::*;
  use assert_matches::assert_matches;
  use eyre::eyre;
  use std::num::{IntErrorKind, ParseIntError};

  #[test]
  fn should_try_map_ok() {
    fn try_parse(s: &str) -> Result<u32, ParseIntError> {
      s.parse::<u32>()
    }

    fn try_decrement(n: u32) -> eyre::Result<u32> {
      match n {
        0 => Err(eyre!("Can't decrement 0")),
        n => Ok(n - 1),
      }
    }

    fn try_increment(n: u32) -> eyre::Result<u32> {
      match n {
        u32::MAX => Err(eyre!("Can't increment MAX")),
        n => Ok(n + 1),
      }
    }

    let items: Vec<eyre::Result<u32>> = vec!["0", "1", "NaN", "3"]
      .into_iter() // Item=&str
      .map(try_parse) // Item=Result<u32,ParseIntError>
      .try_map_ok(try_decrement) // Item=eyre::Result<u32>
      .try_map_ok(try_increment) // Item=eyre::Result<u32>
      .collect();

    assert_matches!(items.get(0).unwrap(), Err(e) => {
      assert_eq!(e.to_string(), "Can't decrement 0");
    });
    assert_matches!(items.get(1).unwrap(), Ok(v) => {
      assert_eq!(v, &1);
    });
    assert_matches!(items.get(2).unwrap(), Err(e) => {
      assert_matches!(e.downcast_ref::<ParseIntError>(), Some(e) => {
        assert_eq!(e.kind(), &IntErrorKind::InvalidDigit);
      })
    });
    assert_matches!(items.get(3).unwrap(), Ok(v) => {
      assert_eq!(v, &3);
    });
  }
}
