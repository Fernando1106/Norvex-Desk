import 'package:flutter/material.dart';

/// Norvex Desk: the colours the shared theme has no role for.
/// The rest of the palette is in `MyTheme`.
class NorvexColors {
  NorvexColors._();

  static const double cardRadius = 18;

  static bool _dark(BuildContext context) =>
      Theme.of(context).brightness == Brightness.dark;

  static Color _pick(BuildContext context, int dark, int light) =>
      Color(_dark(context) ? dark : light);

  static Color card(BuildContext context) =>
      Theme.of(context).colorScheme.background;

  /// A surface on top of a card, such as a peer or a secondary button.
  static Color raised(BuildContext context) =>
      _pick(context, 0xFF262A37, 0xFFFFFFFF);

  static Color line(BuildContext context) =>
      _pick(context, 0xFF363B4B, 0xFFD3DAEA);

  static Color soft(BuildContext context) =>
      _pick(context, 0xFFA9ADBD, 0xFF5A6072);

  static Color emphasis(BuildContext context) =>
      _pick(context, 0xFFB7C8FF, 0xFF1F4FC4);

  static Color selected(BuildContext context) =>
      _pick(context, 0xFF2A478F, 0xFFD3E0FF);

  static Color onSelected(BuildContext context) =>
      _pick(context, 0xFFDBE4FF, 0xFF17367F);

  static Color notice(BuildContext context) =>
      _pick(context, 0xFF1D2A4D, 0xFFDDE8FF);

  static Color onNotice(BuildContext context) =>
      _pick(context, 0xFFC0CBEA, 0xFF33456F);

  /// Behind the white system icon of a peer that has no picture.
  static Color thumb(BuildContext context) =>
      _pick(context, 0xFF24304F, 0xFF5D80D2);

  static BoxDecoration cardDecoration(BuildContext context, {Color? color}) =>
      BoxDecoration(
        color: color ?? card(context),
        borderRadius: BorderRadius.circular(cardRadius),
      );
}
