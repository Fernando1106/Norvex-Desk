import 'package:flutter/material.dart';
import 'package:flutter_hbb/consts.dart';
import 'package:flutter_hbb/norvex/style.dart';

/// What the update dialogs show: the logo, the version and how far it is.
class NorvexUpdateStatus extends StatelessWidget {
  static const _barColor = Color(0xFF1F6BFF);

  final String version;

  /// In bytes; without a total the bar just runs.
  final int downloaded;
  final int? total;

  const NorvexUpdateStatus(
      {Key? key, required this.version, this.downloaded = 0, this.total})
      : super(key: key);

  static String _mb(int bytes) => (bytes / (1024 * 1024)).toStringAsFixed(1);

  @override
  Widget build(BuildContext context) {
    final total = this.total;
    final value = total == null
        ? null
        : total == 0
            ? 1.0
            : (downloaded / total).clamp(0.0, 1.0);
    final small = TextStyle(
        fontSize: 12,
        color: NorvexColors.soft(context),
        fontFeatures: const [FontFeature.tabularFigures()]);
    return SizedBox(
      width: 380,
      child: Row(children: [
        Image.asset('assets/norvex_logo.png',
            width: 56, height: 56, filterQuality: FilterQuality.medium),
        const SizedBox(width: 16),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Text('$kNorvexDisplayName $version'.trim(),
                  style: const TextStyle(
                      fontSize: 14, fontWeight: FontWeight.w500)),
              const SizedBox(height: 10),
              LinearProgressIndicator(
                value: value,
                minHeight: 8,
                borderRadius: BorderRadius.circular(4),
                backgroundColor: NorvexColors.line(context),
                valueColor: const AlwaysStoppedAnimation<Color>(_barColor),
              ),
              if (value != null)
                Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Text('${_mb(downloaded)} / ${_mb(total!)} MB',
                          style: small),
                      Text('${(value * 100).floor()} %', style: small),
                    ],
                  ),
                ),
            ],
          ),
        ),
      ]),
    );
  }
}
