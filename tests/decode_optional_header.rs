use rust_pe_header::pe::{decode, structs::optional_header::OptionalHeader};

fn write_u16(data: &mut [u8], offset: usize, value: u16) {
    data[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn write_u32(data: &mut [u8], offset: usize, value: u32) {
    data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

#[test]
fn decodes_pe32_stack_fields_and_data_directories() {
    let pe_start = 16;
    let mut data = vec![0; pe_start + 248];
    write_u16(&mut data, pe_start + 24, 0x10B);
    write_u32(&mut data, pe_start + 96, 0x1111_1111);
    write_u32(&mut data, pe_start + 100, 0x2222_2222);
    write_u32(&mut data, pe_start + 104, 0x3333_3333);
    write_u32(&mut data, pe_start + 108, 0x4444_4444);
    write_u32(&mut data, pe_start + 112, 0x5555_5555);
    write_u32(&mut data, pe_start + 116, 16);
    for index in 0..16 {
        write_u32(&mut data, pe_start + 120 + index * 8, 0x1000 + index as u32);
        write_u32(&mut data, pe_start + 124 + index * 8, 0x2000 + index as u32);
    }

    let header = decode(data, pe_start).unwrap();
    let OptionalHeader::OptionalHeader32(optional) = header.optional_header else {
        panic!("expected PE32 optional header");
    };
    assert_eq!(optional.size_of_stack_reserve, 0x1111_1111);
    assert_eq!(optional.size_of_stack_commit, 0x2222_2222);
    assert_eq!(optional.size_of_heap_reserve, 0x3333_3333);
    assert_eq!(optional.size_of_heap_commit, 0x4444_4444);
    assert_eq!(optional.loader_flags, 0x5555_5555);
    assert_eq!(optional.number_of_rva_and_sizes, 16);
    for (index, directory) in optional.data_directory.iter().enumerate() {
        assert_eq!(directory.virtual_address, 0x1000 + index as u32);
        assert_eq!(directory.size, 0x2000 + index as u32);
    }
}

#[test]
fn decodes_pe32_plus_data_directories() {
    let pe_start = 16;
    let mut data = vec![0; pe_start + 264];
    write_u16(&mut data, pe_start + 24, 0x20B);
    write_u32(&mut data, pe_start + 132, 16);
    for index in 0..16 {
        write_u32(&mut data, pe_start + 136 + index * 8, 0x3000 + index as u32);
        write_u32(&mut data, pe_start + 140 + index * 8, 0x4000 + index as u32);
    }

    let header = decode(data, pe_start).unwrap();
    let OptionalHeader::OptionalHeader64(optional) = header.optional_header else {
        panic!("expected PE32+ optional header");
    };
    assert_eq!(optional.number_of_rva_and_sizes, 16);
    for (index, directory) in optional.data_directory.iter().enumerate() {
        assert_eq!(directory.virtual_address, 0x3000 + index as u32);
        assert_eq!(directory.size, 0x4000 + index as u32);
    }
}
