import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/consts.dart';
import 'package:flutter_hbb/norvex/style.dart';

/// The controls of the Settings page, without changing them anywhere else.
class NorvexSettingsTheme extends StatelessWidget {
  final Widget child;

  const NorvexSettingsTheme({Key? key, required this.child}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final buttonStyle = ButtonStyle(
      elevation: MaterialStateProperty.all(0),
      minimumSize: MaterialStateProperty.all(const Size(64, 40)),
      shape: MaterialStateProperty.all(const StadiumBorder()),
      textStyle: MaterialStateProperty.all(const TextStyle(
          fontFamily: kNorvexFont, fontSize: 14, fontWeight: FontWeight.w500)),
    );
    return Theme(
      data: theme.copyWith(
        dividerColor: NorvexColors.line(context),
        elevatedButtonTheme: ElevatedButtonThemeData(
            style: buttonStyle.merge(theme.elevatedButtonTheme.style)),
        sliderTheme: theme.sliderTheme.copyWith(
          activeTrackColor: MyTheme.accent,
          inactiveTrackColor: NorvexColors.line(context),
          thumbColor: MyTheme.accent,
          activeTickMarkColor: Colors.transparent,
          inactiveTickMarkColor: Colors.transparent,
        ),
        inputDecorationTheme: theme.inputDecorationTheme.copyWith(
          fillColor: NorvexColors.raised(context),
          border: OutlineInputBorder(borderRadius: BorderRadius.circular(12)),
        ),
      ),
      child: child,
    );
  }
}

class NorvexSettingsMenuItem extends StatelessWidget {
  final IconData icon;
  final String label;
  final bool selected;
  final VoidCallback onTap;

  const NorvexSettingsMenuItem(
      {Key? key,
      required this.icon,
      required this.label,
      required this.selected,
      required this.onTap})
      : super(key: key);

  @override
  Widget build(BuildContext context) {
    final color = selected ? NorvexColors.onSelected(context) : null;
    return Padding(
      padding: const EdgeInsets.fromLTRB(8, 0, 8, 4),
      child: Semantics(
        button: true,
        selected: selected,
        child: Material(
          color: selected ? NorvexColors.selected(context) : Colors.transparent,
          borderRadius: BorderRadius.circular(20),
          child: InkWell(
            borderRadius: BorderRadius.circular(20),
            onTap: onTap,
            child: SizedBox(
              height: 40,
              child: Row(children: [
                const SizedBox(width: 12),
                Icon(icon,
                    size: 19, color: color ?? NorvexColors.soft(context)),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                          fontSize: 14,
                          color: color,
                          fontWeight:
                              selected ? FontWeight.w500 : FontWeight.w400)),
                ),
                const SizedBox(width: 8),
              ]),
            ),
          ),
        ),
      ),
    );
  }
}
