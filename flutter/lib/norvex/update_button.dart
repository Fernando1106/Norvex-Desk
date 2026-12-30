import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/desktop/widgets/update_progress.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:flutter_hbb/norvex/style.dart';
import 'package:url_launcher/url_launcher.dart';

/// Looks for a new version when asked, without waiting for the next automatic check.
class NorvexUpdateButton extends StatefulWidget {
  const NorvexUpdateButton({Key? key}) : super(key: key);

  @override
  State<NorvexUpdateButton> createState() => _NorvexUpdateButtonState();
}

class _NorvexUpdateButtonState extends State<NorvexUpdateButton> {
  bool _checking = false;
  String _releaseUrl = '';
  String _status = '';

  Future<void> _check() async {
    setState(() {
      _checking = true;
      _status = '';
    });
    final result = await bind.mainGetCommon(key: 'norvex-check-update');
    if (!mounted) return;
    setState(() {
      _checking = false;
      if (result.startsWith('error:')) {
        _status = translate('Could not check for updates');
      } else if (result.isEmpty) {
        _status = translate('You have the latest version');
      } else {
        _releaseUrl = result;
        _status =
            '${translate('New version available')}: ${bind.mainGetNewVersion()}';
      }
    });
  }

  void _update() {
    if ((isWindows || isMacOS) && bind.mainIsInstalled()) {
      handleUpdate(_releaseUrl);
    } else {
      launchUrl(Uri.parse(_releaseUrl));
    }
  }

  @override
  Widget build(BuildContext context) {
    return Wrap(
      spacing: 12,
      runSpacing: 8,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        if (_releaseUrl.isEmpty)
          dialogButton(
              _checking ? 'Checking for updates...' : 'Check for updates',
              onPressed: _checking ? null : _check)
        else
          dialogButton('Update', onPressed: _update),
        if (_status.isNotEmpty)
          Text(_status, style: TextStyle(color: NorvexColors.soft(context))),
      ],
    );
  }
}
