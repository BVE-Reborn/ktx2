mod tests {
    use ktx2::{Header, LevelIndex, ParseError, Reader};

    const TEXTURE: &[u8] = include_bytes!("../data/test_tex.ktx2");

    #[test]
    fn level_index_matches_levels_in_base_first_order() -> Result<(), ParseError> {
        let reader = Reader::new(TEXTURE)?;
        let index = reader.level_index();
        assert_eq!(index.len(), 11);

        for (mip, (entry, level)) in index.zip(reader.levels()).enumerate() {
            let start = entry.byte_offset as usize;
            let end = start + entry.byte_length as usize;
            assert_eq!(&TEXTURE[start..end], level.data);
            assert_eq!(entry.uncompressed_byte_length, level.uncompressed_byte_length);
            if mip == 0 {
                assert_eq!(entry.byte_length, 1024 * 512 * 4);
            }
        }
        Ok(())
    }

    #[test]
    fn zero_level_count_still_exposes_the_base_level() -> Result<(), ParseError> {
        let mut data = TEXTURE.to_vec();
        let mut header = Reader::new(&data)?.header();
        header.level_count = 0;
        data[..Header::LENGTH].copy_from_slice(&header.as_bytes());

        assert_eq!(Reader::new(&data)?.level_index().len(), 1);
        Ok(())
    }

    #[test]
    fn constructor_rejects_truncated_level_index() -> Result<(), ParseError> {
        let mut header = Reader::new(TEXTURE)?.header();
        header.level_count = 1;
        // Keep the other sections in bounds with only a partial index entry available.
        header.index.dfd_byte_offset = Header::LENGTH as u32;
        header.index.dfd_byte_length = 4;
        header.index.kvd_byte_offset = 0;
        header.index.kvd_byte_length = 0;
        let mut data = header.as_bytes().to_vec();
        data.resize(Header::LENGTH + LevelIndex::LENGTH - 1, 0);

        assert!(matches!(Reader::new(data), Err(ParseError::UnexpectedEnd)));
        Ok(())
    }

    #[test]
    fn constructor_rejects_out_of_bounds_level_data() {
        let truncated = &TEXTURE[..TEXTURE.len() - 1];
        assert!(matches!(Reader::new(truncated), Err(ParseError::UnexpectedEnd)));
    }
}
