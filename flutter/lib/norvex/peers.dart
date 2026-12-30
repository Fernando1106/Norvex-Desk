import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/models/peer_model.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:flutter_hbb/norvex/style.dart';
import 'package:get/get.dart';

const double _minPeerCardWidth = 150;
const double kNorvexPeerCardHeight = 138;

/// The width that makes a row of cards fill [available], with as many of them
/// as fit. The grid leaves [gap] after every card, the last one included.
double norvexPeerCardWidth(double available, double gap) {
  final columns = (available / (_minPeerCardWidth + gap)).floor();
  if (columns < 1) return available;
  return (available / columns).floorToDouble() - gap;
}

const _tabStyle = TextStyle(fontSize: 12.5, height: 1.2);
const double _tabIconSize = 17;
const double _tabPadding = 10;
const double _tabIconGap = 6;
const double _tabGap = 4;

/// The tabs that show their name next to the icon: the current one always,
/// the others in order while there is room for them.
Set<int> norvexNamedTabs(BuildContext context, double width, List<int> tabs,
    int current, String Function(int) nameOf) {
  double nameWidth(int tab) {
    final painter = TextPainter(
      text: TextSpan(
          text: nameOf(tab),
          style: DefaultTextStyle.of(context).style.merge(_tabStyle)),
      textDirection: Directionality.of(context),
      textScaler: MediaQuery.textScalerOf(context),
      maxLines: 1,
    )..layout();
    final w = painter.width + _tabIconGap;
    painter.dispose();
    return w;
  }

  final named = <int>{};
  var left =
      width - tabs.length * (_tabIconSize + 2 * _tabPadding + _tabGap) - 1;
  for (final tab in [current, ...tabs.where((t) => t != current)]) {
    left -= nameWidth(tab);
    if (left < 0 && tab != current) break;
    named.add(tab);
  }
  return named;
}

class NorvexPeerTab extends StatelessWidget {
  final IconData icon;
  final String? name;
  final bool selected;
  final bool hovered;

  const NorvexPeerTab(
      {Key? key,
      required this.icon,
      required this.name,
      required this.selected,
      required this.hovered})
      : super(key: key);

  @override
  Widget build(BuildContext context) {
    final color = selected
        ? NorvexColors.onSelected(context)
        : NorvexColors.soft(context);
    final name = this.name;
    return Container(
      margin: const EdgeInsets.only(right: _tabGap),
      padding: const EdgeInsets.symmetric(horizontal: _tabPadding),
      decoration: BoxDecoration(
        color: selected
            ? NorvexColors.selected(context)
            : hovered
                ? NorvexColors.raised(context)
                : null,
        borderRadius: BorderRadius.circular(16),
      ),
      child: Row(mainAxisSize: MainAxisSize.min, children: [
        Icon(icon, size: _tabIconSize, color: color),
        if (name != null) ...[
          const SizedBox(width: _tabIconGap),
          Text(name, maxLines: 1, style: _tabStyle.copyWith(color: color)),
        ],
      ]),
    );
  }
}

/// When each picture on screen was saved: the image cache only knows its path,
/// which is the same after the peer changes its wallpaper.
final _savedAt = <String, String>{};

/// The wallpaper of a peer, kept by `src/norvex/wallpaper.rs` the last time we
/// connected to it.
FileImage? _wallpaperOf(Peer peer) {
  if (!isDesktop) return null;
  final found = bind.mainGetCommonSync(key: 'norvex-wallpaper-${peer.id}');
  final bar = found.indexOf('|');
  if (bar < 0) return null;
  final savedAt = found.substring(0, bar);
  final image = FileImage(File(found.substring(bar + 1)));
  if (_savedAt[peer.id] != savedAt) {
    image.evict();
    _savedAt[peer.id] = savedAt;
  }
  return image;
}

/// The picture of a peer: its wallpaper, or its system on a plain colour.
class NorvexPeerThumb extends StatelessWidget {
  final Peer peer;
  const NorvexPeerThumb({Key? key, required this.peer}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    final wallpaper = _wallpaperOf(peer);
    if (wallpaper == null) return _system(context);
    return Image(
      key: ValueKey(_savedAt[peer.id]),
      image: wallpaper,
      fit: BoxFit.cover,
      errorBuilder: (context, _, __) => _system(context),
    );
  }

  Widget _system(BuildContext context) => Container(
        color: NorvexColors.thumb(context),
        alignment: Alignment.center,
        child: getPlatformImage(peer.platform, size: 34).marginAll(8),
      );
}
