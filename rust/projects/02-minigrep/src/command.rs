use crate::errors::AppError;

#[derive(Debug)]
pub struct Cli {
    pub word: String,
    pub path: String,
    pub ignore_case: bool,
}

pub fn parse_args(args: &[String]) -> Result<Cli, AppError> {
    let word = args.get(1).ok_or(AppError::WordNotFound);

    let path = args.get(2).ok_or(AppError::PathNotFound);

    let ignore_case = args.get(3).is_some_and(|x| x == "-i");

    Ok(Cli {
        word: String::from(word?),
        path: String::from(path?),
        ignore_case,
    })
}
