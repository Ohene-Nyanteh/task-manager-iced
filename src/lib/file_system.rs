use nfd::Response;

pub fn handle_file() -> Option<Vec<String>> {
    let result = nfd::open_file_dialog(None, None).unwrap_or_else(|_| {
        panic!("An Error Occured!");
    });

    match result {
        Response::Okay(file_path) => {
            println!("File path = {:?}", file_path);
            Some(vec![file_path])
        }
        Response::OkayMultiple(files) =>{
            println!("Files {:?}", files);
            Some(files)
        },
        Response::Cancel => {
            println!("User canceled");
            None
        },
    }
}
