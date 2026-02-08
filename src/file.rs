fn is_path_valid(path: &str) -> bool {
    std::path::Path::new(path).exists()
}
