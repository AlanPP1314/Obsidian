//! Statistics kernels. The default implementation reproduces numpy's
//! pairwise summation and two-pass standard deviation bit-for-bit.

pub mod capability;
pub mod distribution;
pub mod numpy;

pub use capability::{compute_capability, compute_one_row_stats, OneRowStats};
pub use distribution::{
    compute_bins, describe_distribution, histogram_density, iqr_filter, normal_curve, normal_pdf,
    pass_fail_pen_color, percentile, DescribeDistribution,
};
pub use numpy::{
    compute_stats_for_column, compute_stats_for_values, mean, pairwise_sum, std, StatKernel,
    StreamingKernel,
};

pub use ft_domain::{CapabilityStats, ColumnData, SeriesStats, StatValue};
