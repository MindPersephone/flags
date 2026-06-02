/// Calculate the size of a tiff given a number of rows, columns, and bytes per pixel
pub fn calculate_image_size(rows: u32, columns: u32, bytes_per_pixel: u32) -> u32 {
    let header_size = 100; // TODO: work out real size for tiff header
    let row_extra = 4; // number of bytes per row in the offset table.

    // this is assuming we need a pixel for every real pixel. We could probably be smarter
    // reusing rows, but that depends on the pattern we are displaying.
    let size = (columns * bytes_per_pixel * rows) + (rows * row_extra) + header_size;

    return size;
}

/// Calculate the size of a number of bytes after base64 encoding
pub fn size_encoded_base64(input_size: u32) -> u32 {
    let code_size = ((input_size * 4) / 3);
    let padding_size = if (input_size % 3) > 0 {
        (3 - (input_size % 3))
    } else {
        0
    };
    let total_size = code_size + padding_size;

    return total_size;
}

pub fn calculate_image_dimentions(rows: u32, columns: u32) -> (u32, u32, u32) {
    let max_size = rows * columns;
    let bytes = 3;

    // Yes this is brute force stupid, but I don't have to think about it, and its all pure cpu math so
    // should be stupid fast for the scale of images we can encode into a single screen of terminal.
    for columns in 2..1000 {
        let rows = columns * 2 / 3;
        let raw_size = calculate_image_size(rows, columns, bytes);
        let encoded_size = size_encoded_base64(raw_size);
        if encoded_size > max_size {
            return (columns - 1, (columns - 1) * 2 / 3, bytes);
        }
    }

    (0, 0, bytes)
}
