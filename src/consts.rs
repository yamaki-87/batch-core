#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchStatus {
    Pending,
    Running,
    Succeeded,
    Failed,
}

impl BatchStatus {
    pub fn as_i16(self) -> i16 {
        match self {
            BatchStatus::Pending => 0,
            BatchStatus::Running => 1,
            BatchStatus::Succeeded => 2,
            BatchStatus::Failed => 9,
        }
    }

    pub fn from_i16(value: i16) -> Self {
        match value {
            0 => BatchStatus::Pending,
            1 => BatchStatus::Running,
            2 => BatchStatus::Succeeded,
            9 => BatchStatus::Failed,
            _ => panic!("不正な値です: {}", value),
        }
    }

    pub fn is_succeeded(&self) -> bool {
        *self == BatchStatus::Succeeded
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_batch_status_as_i16() {
        assert_eq!(BatchStatus::Pending.as_i16(), 0);
        assert_eq!(BatchStatus::Running.as_i16(), 1);
        assert_eq!(BatchStatus::Succeeded.as_i16(), 2);
        assert_eq!(BatchStatus::Failed.as_i16(), 9);
    }

    #[test]
    fn test_batch_status_from_i16() {
        assert_eq!(BatchStatus::from_i16(0), BatchStatus::Pending);
        assert_eq!(BatchStatus::from_i16(1), BatchStatus::Running);
        assert_eq!(BatchStatus::from_i16(2), BatchStatus::Succeeded);
        assert_eq!(BatchStatus::from_i16(9), BatchStatus::Failed);
    }

    #[test]
    #[should_panic(expected = "不正な値です: 1000")]
    fn test_batch_status_from_i16_invalid() {
        BatchStatus::from_i16(1000);
    }

    #[test]
    fn test_batch_status_is_succeeded() {
        assert!(BatchStatus::Succeeded.is_succeeded());
        assert!(!BatchStatus::Pending.is_succeeded());
        assert!(!BatchStatus::Running.is_succeeded());
        assert!(!BatchStatus::Failed.is_succeeded());
    }
}
