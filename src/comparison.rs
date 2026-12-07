use crate::model::{ChannelInfo, OpenLog, ReadResult, Sample, read_range};

pub use crate::model::CurveLocation;

pub struct StoredSample {
    pub location: CurveLocation,
    pub sample: Sample,
}

pub struct ExactMatches {
    pub reference: StoredSample,
    pub matches: Vec<StoredSample>,
}

pub(crate) fn find_matches(
    log: &dyn OpenLog,
    location: CurveLocation,
    row: usize,
) -> ReadResult<ExactMatches> {
    let frames = &log.catalog().frames;
    let frame = &frames[location.frame];
    let curve = &frame.channels[location.channel];
    let reference = stored_sample(log, location, row)?;
    let mut matches = Vec::new();
    for (frame_id, candidate) in frames.iter().enumerate() {
        if candidate.row_count != frame.row_count
            || candidate.axis != frame.axis
            || !same_encoding(&frame.depth, &candidate.depth)
        {
            continue;
        }
        for (channel_id, channel) in candidate.channels.iter().enumerate() {
            let other = CurveLocation {
                frame: frame_id,
                channel: channel_id,
            };
            if other != location
                && same_encoding(curve, channel)
                && log.same_stored_samples(location, other, frame.row_count)?
            {
                matches.push(stored_sample(log, other, row)?);
            }
        }
    }
    Ok(ExactMatches { reference, matches })
}

fn same_encoding(left: &ChannelInfo, right: &ChannelInfo) -> bool {
    left.representation_code == right.representation_code && left.unit == right.unit
}

fn stored_sample(
    log: &dyn OpenLog,
    location: CurveLocation,
    row: usize,
) -> ReadResult<StoredSample> {
    let mut samples = read_range(log, location.frame, location.channel, row - 1..row)?;
    let sample = samples
        .pop()
        .ok_or("La fila no está disponible en la curva.")?;
    Ok(StoredSample { location, sample })
}
