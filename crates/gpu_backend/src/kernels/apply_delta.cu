extern "C" __global__
void apply_delta_kernel(
    float* node_payloads,
    const int* node_indices,
    const float* delta_values,
    int num_deltas
) {
    int idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx >= num_deltas) return;

    int node_idx = node_indices[idx];
    float delta = delta_values[idx];

    node_payloads[node_idx] += delta;
}
