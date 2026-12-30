import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/common/widgets/animated_rotation_widget.dart';
import 'package:flutter_hbb/desktop/pages/desktop_setting_page.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:flutter_hbb/models/server_model.dart';
import 'package:flutter_hbb/norvex/style.dart';
import 'package:provider/provider.dart';
import 'package:url_launcher/url_launcher.dart';

/// What somebody else needs to reach this computer.
class NorvexIdCard extends StatelessWidget {
  const NorvexIdCard({Key? key}) : super(key: key);

  @override
  Widget build(BuildContext context) {
    final soft = TextStyle(fontSize: 12, color: NorvexColors.soft(context));
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 14, 10, 12),
      decoration: NorvexColors.cardDecoration(context),
      child: Consumer<ServerModel>(builder: (context, model, _) {
        final showOneTime = model.approveMode != 'click' &&
            model.verificationMethod != kUsePermanentPassword;
        return Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(translate('Your Desktop'),
                style: const TextStyle(
                    fontSize: 15, fontWeight: FontWeight.w500)),
            const SizedBox(height: 4),
            Text(translate('desk_tip'), style: soft),
            const SizedBox(height: 14),
            Text(translate('ID'), style: soft),
            Row(children: [
              Expanded(
                child: _value(
                    model.serverId,
                    TextStyle(
                        fontSize: 21,
                        fontWeight: FontWeight.w500,
                        color: NorvexColors.emphasis(context))),
              ),
              _copyButton(model.serverId),
            ]),
            Padding(
              padding: const EdgeInsets.fromLTRB(0, 8, 6, 10),
              child: Divider(height: 1, color: NorvexColors.line(context)),
            ),
            Text(translate('One-time Password'), style: soft),
            Row(children: [
              Expanded(
                child: _value(
                    model.serverPasswd,
                    const TextStyle(
                        fontSize: 16, fontWeight: FontWeight.w500)),
              ),
              if (showOneTime) _copyButton(model.serverPasswd),
              if (showOneTime)
                AnimatedRotationWidget(
                  onPressed: () => bind.mainUpdateTemporaryPassword(),
                  child: Tooltip(
                    message: translate('Refresh Password'),
                    child: const _SmallIcon(Icons.refresh_rounded),
                  ),
                ),
              if (!bind.isDisableSettings())
                NorvexIconButton(
                  icon: Icons.edit_outlined,
                  tooltip: translate('Change Password'),
                  onTap: () =>
                      DesktopSettingPage.switch2page(SettingsTabKey.safety),
                ),
            ]),
          ],
        );
      }),
    );
  }

  Widget _value(TextEditingController controller, TextStyle style) =>
      ValueListenableBuilder<TextEditingValue>(
        valueListenable: controller,
        builder: (_, value, __) => FittedBox(
          fit: BoxFit.scaleDown,
          alignment: Alignment.centerLeft,
          child: Text(value.text, maxLines: 1, style: style),
        ),
      );

  Widget _copyButton(TextEditingController controller) => NorvexIconButton(
        icon: Icons.copy_rounded,
        tooltip: translate('Copy'),
        onTap: () {
          Clipboard.setData(ClipboardData(text: controller.text));
          showToast(translate('Copied'));
        },
      );
}

class _SmallIcon extends StatelessWidget {
  final IconData icon;
  const _SmallIcon(this.icon);

  @override
  Widget build(BuildContext context) => Padding(
        padding: const EdgeInsets.all(5),
        child: Icon(icon, size: 17, color: NorvexColors.soft(context)),
      );
}

class NorvexIconButton extends StatelessWidget {
  final IconData icon;
  final String tooltip;
  final VoidCallback onTap;

  const NorvexIconButton(
      {Key? key,
      required this.icon,
      required this.tooltip,
      required this.onTap})
      : super(key: key);

  @override
  Widget build(BuildContext context) => Tooltip(
        message: tooltip,
        excludeFromSemantics: true,
        child: Semantics(
          button: true,
          label: tooltip,
          child: Material(
            type: MaterialType.transparency,
            child: InkWell(
              borderRadius: BorderRadius.circular(9),
              onTap: onTap,
              child: _SmallIcon(icon),
            ),
          ),
        ),
      );
}

/// A secondary action: an icon and its name on a rounded button.
class NorvexPill extends StatelessWidget {
  final IconData icon;
  final String label;
  final VoidCallback onTap;

  const NorvexPill(
      {Key? key, required this.icon, required this.label, required this.onTap})
      : super(key: key);

  @override
  Widget build(BuildContext context) => Semantics(
        button: true,
        child: Material(
          color: NorvexColors.raised(context),
          borderRadius: BorderRadius.circular(16),
          child: InkWell(
            borderRadius: BorderRadius.circular(16),
            onTap: onTap,
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
              child: Row(mainAxisSize: MainAxisSize.min, children: [
                Icon(icon, size: 16, color: NorvexColors.soft(context)),
                const SizedBox(width: 6),
                Text(label,
                    style: const TextStyle(fontSize: 12.5, height: 1.2)),
              ]),
            ),
          ),
        ),
      );
}

/// The install, update and warning notices of the main window.
class NorvexNoticeCard extends StatelessWidget {
  final String title;
  final String content;
  final String button;
  final VoidCallback onPressed;
  final String? help;
  final String? link;
  final VoidCallback? onClose;

  const NorvexNoticeCard(
      {Key? key,
      required this.title,
      required this.content,
      required this.button,
      required this.onPressed,
      this.help,
      this.link,
      this.onClose})
      : super(key: key);

  @override
  Widget build(BuildContext context) {
    final onClose = this.onClose;
    final link = this.link;
    return Container(
      width: double.infinity,
      margin: const EdgeInsets.only(top: 12),
      padding: const EdgeInsets.fromLTRB(16, 12, 12, 14),
      decoration: NorvexColors.cardDecoration(context,
          color: NorvexColors.notice(context)),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(children: [
            Expanded(
              child: Text(title,
                  style: const TextStyle(
                      fontSize: 14, fontWeight: FontWeight.w500)),
            ),
            if (onClose != null)
              NorvexIconButton(
                  icon: Icons.close_rounded,
                  tooltip: translate('Close'),
                  onTap: onClose),
          ]),
          if (content.isNotEmpty)
            Padding(
              padding: const EdgeInsets.only(top: 4),
              child: Text(content,
                  style: TextStyle(
                      fontSize: 12,
                      height: 1.35,
                      color: NorvexColors.onNotice(context))),
            ),
          if (button.isNotEmpty || (help != null && link != null))
            Padding(
              padding: const EdgeInsets.only(top: 10),
              child: Wrap(
                spacing: 10,
                runSpacing: 6,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  if (button.isNotEmpty)
                    SizedBox(
                      height: 30,
                      child: ElevatedButton(
                        style: ElevatedButton.styleFrom(
                            elevation: 0, shape: const StadiumBorder()),
                        onPressed: onPressed,
                        child: Text(button),
                      ),
                    ),
                  if (help != null && link != null)
                    InkWell(
                      onTap: () => launchUrl(Uri.parse(link)),
                      child: Text(help!,
                          style: TextStyle(
                              fontSize: 12,
                              decoration: TextDecoration.underline,
                              color: NorvexColors.onNotice(context))),
                    ),
                ],
              ),
            ),
        ],
      ),
    );
  }
}
