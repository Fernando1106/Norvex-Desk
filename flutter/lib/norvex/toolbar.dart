import 'package:flutter/material.dart';
import 'package:flutter_hbb/norvex/style.dart';

/// The look of the bar shown during a connection. A button is plain until what
/// it does is on; blue and red are left for what is on, recording or closing.
class NorvexToolbar {
  NorvexToolbar._();

  static const Color plain = Colors.transparent;
  static const Color hoverPlain = Color(0x331F6BFF);
  static const double radius = 16;

  /// Between the bar and the edge of the window it is docked to.
  static const double gap = 6;

  /// Opens a menu below the bar instead of over its lower edge.
  static const Offset menuOffset = Offset(-6, 9);

  static Color icon(BuildContext context, Color background) {
    if (background.alpha == 0xFF) return Colors.white;
    return Theme.of(context).brightness == Brightness.dark
        ? const Color(0xFFDDE1EE)
        : const Color(0xFF3A4054);
  }

  static Color surface(BuildContext context) =>
      Theme.of(context).brightness == Brightness.dark
          ? const Color(0xFF1B1E28)
          : Colors.white;
}

class NorvexToolbarSeparator extends StatelessWidget {
  final bool isHorizontal;

  const NorvexToolbarSeparator({Key? key, required this.isHorizontal})
      : super(key: key);

  @override
  Widget build(BuildContext context) => Container(
        width: isHorizontal ? 1 : 20,
        height: isHorizontal ? 20 : 1,
        margin: isHorizontal
            ? const EdgeInsets.symmetric(horizontal: 6)
            : const EdgeInsets.symmetric(vertical: 6),
        color: NorvexColors.line(context),
      );
}
