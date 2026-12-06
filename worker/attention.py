"""Historical NATTEN inference operators implemented in standard PyTorch."""
import sys
import types

import torch


def neighborhood(length, kernel, dilation, device):
    center = torch.arange(length, device=device)
    lane, position = center % dilation, center // dilation
    last = (length - 1 - lane) // dilation
    start = torch.minimum((position - kernel // 2).clamp_min(0), last - kernel + 1)
    offsets = start[:, None] + torch.arange(kernel, device=device)
    return lane[:, None] + offsets * dilation, offsets - position[:, None] + kernel - 1


def attend(tensor, kernel, dilation, query=None, bias=None, weights=None):
    sizes = tensor.shape[2:-1]
    flat = tensor.reshape(*tensor.shape[:2], -1, tensor.shape[-1])
    axes = [neighborhood(length, kernel, dilation, tensor.device) for length in sizes]
    count = kernel ** len(sizes)
    if query is not None:
        query = query.reshape_as(flat)
    if weights is not None:
        weights = weights.reshape(*tensor.shape[:2], -1, count)
    result = []
    for start in range(0, flat.shape[2], 256):
        points = torch.arange(start, min(start + 256, flat.shape[2]), device=tensor.device)
        if len(sizes) == 1:
            index, relative = (part[points] for part in axes[0])
        else:
            rows, columns = points // sizes[1], points % sizes[1]
            row_idx, row_bias = (part[rows] for part in axes[0])
            col_idx, col_bias = (part[columns] for part in axes[1])
            index = (row_idx[:, :, None] * sizes[1] + col_idx[:, None, :]).flatten(1)
            relative = (row_bias[:, :, None] * (2 * kernel - 1) + col_bias[:, None, :]).flatten(1)
        values = flat[:, :, index, :]
        end = start + len(points)
        if query is not None:
            scores = (query[:, :, start:end, None] * values).sum(-1)
            result.append(scores + bias.flatten(1)[:, relative].unsqueeze(0))
        else:
            result.append((weights[:, :, start:end, :, None] * values).sum(-2))
    return torch.cat(result, dim=2).reshape(*tensor.shape[:-1], count if query is not None else tensor.shape[-1])


def install():
    package = types.ModuleType("natten")
    functional = types.ModuleType("natten.functional")

    def qk(query, key, bias, kernel, dilation):
        return attend(key, kernel, dilation, query=query, bias=bias)

    def av(weights, value, kernel, dilation):
        return attend(value, kernel, dilation, weights=weights)

    functional.natten1dqkrpb = functional.natten2dqkrpb = qk
    functional.natten1dav = functional.natten2dav = av
    package.functional = functional
    sys.modules["natten"] = package
    sys.modules["natten.functional"] = functional
