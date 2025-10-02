pub trait IteratorResultExt<T, E> {
  /// Transform each `Ok` value with `f`, and convert each `Err` value to the
  /// error type of `f`.
  fn try_map_ok<F, T2, E2>(self, f: F) -> impl Iterator<Item = Result<T2, E2>>
  where
    Self: Sized,
    F: FnMut(T) -> Result<T2, E2>,
    E2: From<E>;

  /// Transform each `Ok` value with `f` and filter out `None`, and convert
  /// each `Err` vlaue to the error type of `f`.
  fn try_filter_map_ok<F, T2, E2>(
    self,
    f: F,
  ) -> impl Iterator<Item = Result<T2, E2>>
  where
    Self: Sized,
    F: FnMut(T) -> Result<Option<T2>, E2>,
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

  fn try_filter_map_ok<F, T2, E2>(
    self,
    f: F,
  ) -> impl Iterator<Item = Result<T2, E2>>
  where
    Self: Sized,
    F: FnMut(T) -> Result<Option<T2>, E2>,
    E2: From<E>,
  {
    self.try_map_ok(f).filter_map(
      |r: Result<Option<T2>, E2>| -> Option<Result<T2, E2>> {
        match r {
          Err(e) => Some(Err(e)),
          Ok(Some(v)) => Some(Ok(v)),
          Ok(None) => None,
        }
      },
    )
  }
}

#[cfg(test)]
mod test {
  use super::*;
  use assert_matches::assert_matches;
  use eyre::eyre;
  use std::num::{IntErrorKind, ParseIntError};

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

  fn try_keep_even_and_decrement(n: u32) -> eyre::Result<Option<u32>> {
    match n {
      0 => Err(eyre!("Can't decrement 0")),
      n if (n % 2 == 0) => Ok(Some(n - 1)),
      _ => Ok(None),
    }
  }

  #[test]
  fn should_try_map_ok() {
    let items: Vec<eyre::Result<u32>> = vec!["0", "1", "NaN", "3", "4"]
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
    assert_matches!(items.get(4).unwrap(), Ok(v) => {
      assert_eq!(v, &4);
    });
    assert_eq!(items.len(), 5);
  }

  #[test]
  fn should_try_filter_map_ok() {
    let items: Vec<eyre::Result<u32>> = vec!["0", "1", "NaN", "3", "4"]
      .into_iter() // Item=&str
      .map(try_parse) // Item=Result<u32,ParseIntError>
      .try_filter_map_ok(try_keep_even_and_decrement) // Item=eyre::Result<u32>
      .collect();

    assert_matches!(items.get(0).unwrap(), Err(e) => {
      assert_eq!(e.to_string(), "Can't decrement 0");
    });
    assert_matches!(items.get(1).unwrap(), Err(e) => {
      assert_matches!(e.downcast_ref::<ParseIntError>(), Some(e) => {
        assert_eq!(e.kind(), &IntErrorKind::InvalidDigit);
      })
    });
    assert_matches!(items.get(2).unwrap(), Ok(v) => {
      assert_eq!(v, &3);
    });
    assert_eq!(items.len(), 3);
  }
}
