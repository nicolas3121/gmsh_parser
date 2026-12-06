use super::StepOutcome;
use crate::errors::{LocalParseError, LocalParseResult, ParseErrorKind, Section, ValueType};
use crate::mesh::MeshFormat;

fn parse_mesh_format<'e>(
    window: &[u8],
    edges: &'e [u32],
) -> LocalParseResult<(StepOutcome, &'e [u32], Option<MeshFormat>)> {
    // `$MeshFormat` requires 4 tokens (8 edge offsets):
    // 1. version
    // 2. file_type
    // 3. data_size
    // 4. "$EndMeshFormat"
    if edges.len() < 8 {
        return Ok((StepOutcome::NeedMoreTokens, edges, None));
    }

    let (header_edges, remaining_edges) = edges.split_at(8);

    // 1. Version number
    let (v_start, v_end) = (header_edges[0], header_edges[1]);
    let version_bytes = &window[v_start as usize..v_end as usize];
    let version: f64 = std::str::from_utf8(version_bytes)
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| {
            LocalParseError::with_context(
                v_start,
                ParseErrorKind::InvalidValue(ValueType::Float),
                "version in $MeshFormat",
            )
        })?;

    // Validate version
    if version != 4.1 {
        return Err(LocalParseError::with_context(
            v_start,
            ParseErrorKind::UnsupportedVersion,
            "expected Gmsh version 4.1",
        ));
    }

    // 2. File type
    let (t_start, t_end) = (header_edges[2], header_edges[3]);
    let file_type_bytes = &window[t_start as usize..t_end as usize];
    let is_binary = match file_type_bytes {
        b"0" => false,
        b"1" => true,
        _ => {
            return Err(LocalParseError::with_context(
                t_start,
                ParseErrorKind::InvalidValue(ValueType::UnsignedInt),
                "file-type in $MeshFormat (expected 0 or 1)",
            ));
        }
    };

    // 3. Data size
    let (s_start, s_end) = (header_edges[4], header_edges[5]);
    let data_size_bytes = &window[s_start as usize..s_end as usize];
    let data_size: usize = std::str::from_utf8(data_size_bytes)
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| {
            LocalParseError::with_context(
                s_start,
                ParseErrorKind::InvalidValue(ValueType::UnsignedInt),
                "data-size in $MeshFormat",
            )
        })?;

    // 4. Closing section tag (`$EndMeshFormat`)
    let (end_start, end_end) = (header_edges[6], header_edges[7]);
    let end_tag = &window[end_start as usize..end_end as usize];
    if end_tag != b"$EndMeshFormat" {
        return Err(LocalParseError::with_context(
            end_start,
            ParseErrorKind::UnclosedSection(Section::MeshFormat),
            "expected $EndMeshFormat",
        ));
    }

    let header = MeshFormat {
        version,
        is_binary,
        data_size,
        little_endian: None,
    };

    Ok((StepOutcome::SectionComplete, remaining_edges, Some(header)))
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::lexer;

    #[test]
    fn test_parse_mesh_format_valid() {
        const INPUT: &[u8] = br#"
4.1 0 8
$EndMeshFormat"#;

        let mut edges = [0; INPUT.len() + 8];
        let lex = lexer::scan_token_edges(INPUT, &mut edges, true);
        let active_edges = &edges[..lex.edge_count];

        let expected = MeshFormat {
            version: 4.1,
            is_binary: false,
            data_size: 8,
            little_endian: None,
        };

        let (outcome, remaining, header) =
            parse_mesh_format(INPUT, active_edges).expect("should parse valid $MeshFormat");

        assert_eq!(outcome, StepOutcome::SectionComplete);
        assert!(remaining.is_empty());
        assert_eq!(header, Some(expected));
    }
}
