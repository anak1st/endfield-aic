//! 逆拓扑推拉分层物流调度表构建器（Kahn 下游优先分层）。
//!
//! 核心机制：
//! - 所有非物流状态设备位于第 0 层；
//! - 物流节点（连续路径段与 1×1 功能件）按到下游建筑的最大跳数确定层号
//!   `depth[u] = 1 + max(depth[downstream])`；
//! - 分流器主动推送时和状态设备一样，只看非汇流下游的最大深度；直连设备按第 0 层计，
//!   因此紧跟汇流器的出口不影响分流器自己的推送层；
//! - 在每一层 `k` 内：
//!   1. 先执行 `depth == k` 的 `NodeStep`（腾出本层槽位并整体顺移路径段内部格槽）；
//!   2. 再按 `(是否由路径段起步, 蓝图放置序)` 混合排序执行本层的 `ConvergerPull(depth == k)`
//!      与 `DevicePush(max_non_converger_depth == k)`，以及分流器按自身
//!      `max_non_converger_downstream_depth` 层执行的推送；
//! - 由此自然推导出阻尼越小越早执行、同阻尼先元件后路径段、多非汇流路径共享设备 Push 轮询，
//!   并在末尾补推纯物流闭环上的回边，确保紧凑环路保持满速流通。

use std::collections::VecDeque;

use aic_data::PortFlow;

use crate::compiler::schema::{
    CompiledDevice, CompiledNode, Endpoint, LogisticsNodeKind, TransferAction,
};

/// 编译全区物流图的逆拓扑推拉分层调度表与纯物流闭环回边补偿表。
///
/// 返回 `(主调度表, 闭环回边补偿表)`：
/// 1. 计算所有物流节点到下游建筑的最大跳数 `depth`；
/// 2. 将除分流器外的物流节点按 `depth` 装入分层桶，同时把汇流器 Pull 注册到其自身 `depth` 层；
/// 3. 对每台带非汇流输出口的状态设备，取其所有非汇流下游的 `max(depth)` 作为 Push 层，
///    保证同设备多条非汇流路径共享该次 Push 轮询；
/// 4. 对每个分流器同样只按非汇流下游确定推送层，与设备 Push 和汇流器 Pull 同层排序展开；
/// 5. 逐层按先 `NodeStep`、后混合 `(ConvergerPull / DevicePush / 分流器推送)` 展开为主调度表；
/// 6. 收集所有指向 `depth[v] >= depth[u]` 的非汇流回边节点作为闭环补偿动作。
pub fn build_transfer_schedule(
    nodes: &[CompiledNode],
    devices: &[CompiledDevice],
) -> (Vec<TransferAction>, Vec<TransferAction>) {
    // 1. 计算每个物流节点的逆拓扑深度（下游贴近设备为 1，向上游逐跳递增）。
    let depth = compute_reverse_topo_depths(nodes);
    let max_layer = depth.iter().copied().max().unwrap_or(0);

    let mut node_buckets: Vec<Vec<usize>> = vec![Vec::new(); max_layer + 1];
    let mut pull_push_buckets: Vec<Vec<(bool, usize, TransferAction)>> =
        vec![Vec::new(); max_layer + 1];

    // 2. 将所有物流节点按层分桶，并为汇流器注册本层的被动拉取（ConvergerPull）动作。
    for (nid, node) in nodes.iter().enumerate() {
        let d = depth[nid];
        // 分流器的推送层按非汇流下游计算，与设备 Push 一起进入 pull_push_buckets。
        if node.kind == LogisticsNodeKind::Splitter {
            continue;
        }
        node_buckets[d].push(nid);
        if node.kind.is_converger() && !node.inputs.is_empty() {
            pull_push_buckets[d].push((
                false,
                node.placement_order,
                TransferAction::ConvergerPull(nid),
            ));
        }
    }

    // 3. 为带非汇流输出口的状态设备确定统一的 Push 层号（所有非汇流下游的最大深度）与决胜键。
    for (dev_idx, dev) in devices.iter().enumerate() {
        let mut has_non_conv_out = false;
        let mut max_push_d = 0usize;
        let mut earliest_key: Option<(bool, usize)> = None;

        for port in &dev.ports {
            if port.flow != PortFlow::Output {
                continue;
            }
            let Some(target) = port.link else { continue };
            match target {
                Endpoint::Node(nid) => {
                    // 直连汇流器的出口由汇流器主动 Pull，不计入设备的 Push 层计算。
                    if nodes[nid].kind.is_converger() {
                        continue;
                    }
                    has_non_conv_out = true;
                    max_push_d = max_push_d.max(depth[nid]);
                    let key = (nodes[nid].kind.is_segment(), nodes[nid].placement_order);
                    earliest_key = Some(match earliest_key {
                        Some(prev) => prev.min(key),
                        None => key,
                    });
                }
                Endpoint::DevicePort { device, .. } => {
                    // 设备直连设备深度为 0，与最下游同层即时推送。
                    has_non_conv_out = true;
                    let key = (false, device);
                    earliest_key = Some(match earliest_key {
                        Some(prev) => prev.min(key),
                        None => key,
                    });
                }
            }
        }

        if has_non_conv_out {
            let (is_seg, order) = earliest_key.unwrap_or((false, dev_idx));
            pull_push_buckets[max_push_d].push((
                is_seg,
                order,
                TransferAction::DevicePush(dev_idx),
            ));
        }
    }

    // 4. 分流器的主动推送与设备统一 Push 采用同一层号规则：
    // 只统计非汇流下游，直连设备按第 0 层计；直接贴着汇流器的出口不能把整台分流器的
    // 推送拖到 ConvergerPull 之后。
    for (nid, node) in nodes.iter().enumerate() {
        if node.kind != LogisticsNodeKind::Splitter {
            continue;
        }
        let mut has_non_conv_out = false;
        let mut max_push_d = 0usize;
        for target in &node.outputs {
            match *target {
                Endpoint::Node(target_nid) if nodes[target_nid].kind.is_converger() => {}
                Endpoint::Node(target_nid) => {
                    has_non_conv_out = true;
                    max_push_d = max_push_d.max(depth[target_nid]);
                }
                Endpoint::DevicePort { .. } => {
                    has_non_conv_out = true;
                }
            }
        }
        if has_non_conv_out {
            pull_push_buckets[max_push_d].push((
                false,
                node.placement_order,
                TransferAction::NodeStep(nid),
            ));
        }
    }

    // 5. 从第 0 层到最深层依次展开：先推进本层节点腾出空位，再按决胜键混合执行拉取与推送。
    let mut schedule = Vec::with_capacity(nodes.len() * 2 + devices.len());
    for layer in 0..=max_layer {
        node_buckets[layer]
            .sort_by_key(|&nid| (nodes[nid].kind.is_segment(), nodes[nid].placement_order));
        for &nid in &node_buckets[layer] {
            schedule.push(TransferAction::NodeStep(nid));
        }
        pull_push_buckets[layer].sort_by_key(|&(is_seg, order, _)| (is_seg, order));
        for &(_, _, action) in &pull_push_buckets[layer] {
            schedule.push(action);
        }
    }

    // 6. 识别纯物流闭环上的回边（下游深度 >= 当前深度），在主调度后补推一拍避免环路掉速。
    let mut cycle_followup = Vec::new();
    for (u, node) in nodes.iter().enumerate() {
        let has_back_edge = node.outputs.iter().any(|e| {
            matches!(*e, Endpoint::Node(v) if !nodes[v].kind.is_converger() && depth[v] >= depth[u])
        });
        if has_back_edge {
            cycle_followup.push(TransferAction::NodeStep(u));
        }
    }

    (schedule, cycle_followup)
}

/// 使用 Kahn 逆拓扑分层计算每个物流节点到下游建筑的最大跳数（支持纯物流闭环确定性破环）。
///
/// 算法步骤：
/// 1. 仅针对“物流节点 → 物流节点”内部边构建反向邻接表与出度表；
/// 2. 所有出度为 0 的末端节点（直接接入设备或悬空）赋层号 `1` 并入队；
/// 3. 运行标准 Kahn 反向传播，取所有下游分支的最大跳数作为上游深度；
/// 4. 若仍存在未分层节点（说明构成纯物流闭环），优先挑选有已分层外部出口的汇流器破环，
///    重复传播直到全部节点定层。
fn compute_reverse_topo_depths(nodes: &[CompiledNode]) -> Vec<usize> {
    let n = nodes.len();
    let mut out_deg = vec![0usize; n];
    let mut rev_adj: Vec<Vec<usize>> = vec![Vec::new(); n];

    // 1. 构建物流内部有向图的出度表与反向邻接表。
    for (u, node) in nodes.iter().enumerate() {
        for &target in &node.outputs {
            if let Endpoint::Node(v) = target {
                out_deg[u] += 1;
                rev_adj[v].push(u);
            }
        }
    }

    // 2. 初始化最贴近下游建筑的末端节点（层号 = 1）。
    let mut depth = vec![0usize; n];
    let mut queue = VecDeque::new();
    for u in 0..n {
        if out_deg[u] == 0 {
            depth[u] = 1;
            queue.push_back(u);
        }
    }

    // 3. 标准 Kahn 逆拓扑传播。
    let mut resolved = 0usize;
    drain_kahn_queue(
        &rev_adj,
        &mut out_deg,
        &mut depth,
        &mut queue,
        &mut resolved,
    );

    // 4. 若存在纯物流闭环，按确定性优先级挑选破环点并继续传播，直至全部节点定层。
    while resolved < n {
        let pick = (0..n)
            .filter(|&u| depth[u] == 0 || out_deg[u] > 0)
            .min_by_key(|&u| {
                let is_conv = if nodes[u].kind.is_converger() {
                    0u8
                } else {
                    1u8
                };
                let has_resolved_out =
                    if nodes[u].outputs.iter().any(
                        |e| matches!(e, Endpoint::Node(v) if out_deg[*v] == 0 && depth[*v] > 0),
                    ) {
                        0u8
                    } else {
                        1u8
                    };
                (has_resolved_out, is_conv, nodes[u].placement_order)
            })
            .expect("未分层节点集合非空");

        let base_d = nodes[pick]
            .outputs
            .iter()
            .filter_map(|e| match *e {
                Endpoint::Node(v) if out_deg[v] == 0 && depth[v] > 0 => Some(depth[v] + 1),
                _ => None,
            })
            .max()
            .unwrap_or(1);
        depth[pick] = depth[pick].max(base_d);
        out_deg[pick] = 0;
        queue.push_back(pick);

        drain_kahn_queue(
            &rev_adj,
            &mut out_deg,
            &mut depth,
            &mut queue,
            &mut resolved,
        );
    }

    depth
}

/// 持续弹出已定层队列节点，向其上游传播最大深度并在上游出度归零时入队。
fn drain_kahn_queue(
    rev_adj: &[Vec<usize>],
    out_deg: &mut [usize],
    depth: &mut [usize],
    queue: &mut VecDeque<usize>,
    resolved: &mut usize,
) {
    while let Some(v) = queue.pop_front() {
        *resolved += 1;
        let next_d = depth[v] + 1;
        for &u in &rev_adj[v] {
            if out_deg[u] == 0 {
                continue;
            }
            if next_d > depth[u] {
                depth[u] = next_d;
            }
            out_deg[u] -= 1;
            if out_deg[u] == 0 {
                queue.push_back(u);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use aic_data::{BuildingId, PortKind};

    use super::*;
    use crate::compiler::schema::{ChannelKind, CompiledPort, DeviceBehavior, LogisticsNodeKind};

    /// 构造测试用的极简物流节点（仅关心拓扑连边、类别与放置顺序）。
    fn make_node(
        kind: LogisticsNodeKind,
        order: usize,
        inputs: Vec<Endpoint>,
        outputs: Vec<Endpoint>,
    ) -> CompiledNode {
        CompiledNode {
            base_idx: 0,
            channel: ChannelKind::Belt,
            kind,
            building_kind: None,
            start_pos: [0, 0],
            end_pos: [0, 0],
            cell_offset: order,
            cell_len: 1,
            cell_positions: vec![[0, 0]],
            placement_order: order,
            item_filter: None,
            rate_limit_per_min: None,
            total_limit: None,
            external_source: None,
            inputs,
            outputs,
        }
    }

    /// 构造仅含若干输出口的极简状态设备。
    fn make_device(output_links: Vec<Endpoint>) -> CompiledDevice {
        CompiledDevice {
            base_idx: 0,
            kind: BuildingId::ProtocolStash,
            pos: [0, 0],
            rot: 0,
            disabled: false,
            requires_grid: false,
            in_power_range: true,
            initial_items: Vec::new(),
            ports: output_links
                .into_iter()
                .map(|link| CompiledPort {
                    kind: PortKind::Belt,
                    flow: PortFlow::Output,
                    item_filter: None,
                    link: Some(link),
                })
                .collect(),
            behavior: DeviceBehavior::Passive,
        }
    }

    /// 校验阻尼分层规则：低阻尼汇流路径先于高阻尼非汇流路径执行，且多非汇流出口共享最大深度。
    #[test]
    fn schedule_orders_shorter_damping_earlier_and_lifts_device_push_by_max_non_converger() {
        // 源设备 0 有 3 个出口：
        // - 出口 A 直连汇流器 0（depth = 2：汇流器 0 -> 传送带 1 -> 目标设备）
        // - 出口 B 连短非汇流路径 2（depth = 1：传送带 2 -> 目标设备）
        // - 出口 C 连长非汇流路径 3（depth = 3：传送带 3 -> 准入 4 -> 传送带 5 -> 目标设备）
        // 因为出口 C 深度 3 > 汇流器深度 2，设备 0 的 DevicePush 应被拉高到第 3 层，晚于 ConvergerPull(0)（第 2 层）！
        let nodes = vec![
            make_node(
                LogisticsNodeKind::Converger,
                0,
                vec![Endpoint::DevicePort { device: 0, port: 0 }],
                vec![Endpoint::Node(1)],
            ),
            make_node(
                LogisticsNodeKind::BeltSegment,
                10,
                vec![Endpoint::Node(0)],
                vec![],
            ),
            make_node(
                LogisticsNodeKind::BeltSegment,
                11,
                vec![Endpoint::DevicePort { device: 0, port: 1 }],
                vec![],
            ),
            make_node(
                LogisticsNodeKind::BeltSegment,
                12,
                vec![Endpoint::DevicePort { device: 0, port: 2 }],
                vec![Endpoint::Node(4)],
            ),
            make_node(
                LogisticsNodeKind::Admission,
                1,
                vec![Endpoint::Node(3)],
                vec![Endpoint::Node(5)],
            ),
            make_node(
                LogisticsNodeKind::BeltSegment,
                13,
                vec![Endpoint::Node(4)],
                vec![],
            ),
        ];
        let devices = vec![make_device(vec![
            Endpoint::Node(0),
            Endpoint::Node(2),
            Endpoint::Node(3),
        ])];

        let (sched, followup) = build_transfer_schedule(&nodes, &devices);
        assert!(followup.is_empty(), "无环图不应产生闭环补偿动作");

        let pos_conv_pull = sched
            .iter()
            .position(|&a| a == TransferAction::ConvergerPull(0))
            .expect("应包含汇流器 Pull");
        let pos_dev_push = sched
            .iter()
            .position(|&a| a == TransferAction::DevicePush(0))
            .expect("应包含设备 Push");
        assert!(
            pos_conv_pull < pos_dev_push,
            "存在更长非汇流路径时，汇流器 Pull（第 2 层）应先于设备 Push（第 3 层）执行"
        );
    }

    /// 等深时不能承诺 Push 必先于 Pull：同层仍按 `(是否路径段起步, 放置顺序)` 决胜。
    #[test]
    fn schedule_breaks_equal_depth_by_same_layer_order() {
        let nodes = vec![
            // 非汇流设备出口直接接这段传送带，Push 的决胜键是 (路径段起步=true, 20)。
            make_node(
                LogisticsNodeKind::BeltSegment,
                20,
                vec![Endpoint::DevicePort { device: 0, port: 0 }],
                vec![],
            ),
            // 汇流器注册在 depth=1，按自身放置顺序 0 参与同层排序。
            make_node(
                LogisticsNodeKind::Converger,
                0,
                vec![Endpoint::DevicePort { device: 0, port: 1 }],
                vec![],
            ),
        ];
        let devices = vec![make_device(vec![Endpoint::Node(0), Endpoint::Node(1)])];

        let (schedule, _) = build_transfer_schedule(&nodes, &devices);
        let pull = schedule
            .iter()
            .position(|&action| action == TransferAction::ConvergerPull(1))
            .expect("应包含汇流器 Pull");
        let push = schedule
            .iter()
            .position(|&action| action == TransferAction::DevicePush(0))
            .expect("应包含设备 Push");
        assert!(
            pull < push,
            "等深时汇流器按放置顺序先于以路径段起步的设备 Push"
        );
    }

    /// 校验纯物流闭环能够确定性破环并生成回边补偿动作。
    #[test]
    fn schedule_breaks_pure_logistics_cycle_and_emits_followup() {
        // 2 节点闭环：节点 0 (段) <-> 节点 1 (分流)
        let nodes = vec![
            make_node(
                LogisticsNodeKind::BeltSegment,
                10,
                vec![Endpoint::Node(1)],
                vec![Endpoint::Node(1)],
            ),
            make_node(
                LogisticsNodeKind::Splitter,
                0,
                vec![Endpoint::Node(0)],
                vec![Endpoint::Node(0)],
            ),
        ];
        let (sched, followup) = build_transfer_schedule(&nodes, &[]);
        assert_eq!(sched.len(), 2, "两个闭环节点均应进入主调度表");
        assert!(
            !followup.is_empty(),
            "纯物流闭环应识别回边并生成补偿动作以避免掉速"
        );
    }
}
