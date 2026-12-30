import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/generated_bridge.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:flutter_hbb/norvex/login_required.dart';
import 'package:flutter_hbb/norvex/update_button.dart';
import 'package:flutter_test/flutter_test.dart';

class _Binding extends Fake implements RustdeskImpl {
  String update = '';

  @override
  String translate(
          {required String name, required String locale, dynamic hint}) =>
      name;

  @override
  String mainGetLocalOption({required String key, dynamic hint}) => '';

  @override
  String getLocalFlutterOption({required String k, dynamic hint}) => '';

  @override
  bool isDisableAb({dynamic hint}) => false;

  @override
  bool isDisableGroupPanel({dynamic hint}) => false;

  @override
  bool isDisableAccount({dynamic hint}) => false;

  @override
  Future<String> mainGetCommon({required String key, dynamic hint}) async =>
      key == 'norvex-check-update' ? update : '';

  @override
  String mainGetNewVersion({dynamic hint}) => '1.5.8';
}

void main() {
  final binding = _Binding();

  setUpAll(() async {
    isTest = true;
    platformFFI.setBindingForTesting(binding);
    await initGlobalFFI();
  });

  testWidgets('the button says what it found and then offers the update',
      (tester) async {
    await tester.pumpWidget(
        const MaterialApp(home: Scaffold(body: NorvexUpdateButton())));
    for (final (answer, status) in [
      ('error:no network', 'Could not check for updates'),
      ('', 'You have the latest version'),
      ('https://example.com/tag', 'New version available: 1.5.8'),
    ]) {
      binding.update = answer;
      await tester.tap(find.text('Check for updates'));
      await tester.pumpAndSettle();
      expect(find.text(status), findsOneWidget);
    }
    expect(find.text('Update'), findsOneWidget);
    expect(find.text('Check for updates'), findsNothing);
  });

  test('only the refusal of the public server asks to log in', () {
    const refusal = 'The connection is not allowed.\n\n'
        'Please log in first and try again.';
    expect(norvexNeedsLogin('Connection Error', refusal), isTrue);
    expect(norvexNeedsLogin('Connection Error', 'Remote desktop is offline'),
        isFalse);
    expect(norvexNeedsLogin('Login Error', refusal), isFalse);
  });

  testWidgets('the refusal offers to log in instead of the server text',
      (tester) async {
    await tester.pumpWidget(MaterialApp(
      navigatorKey: globalKey,
      home: const Scaffold(),
    ));
    showNorvexLoginRequired(gFFI.dialogManager, () {});
    await tester.pumpAndSettle();
    expect(find.text('Log in to connect'), findsOneWidget);
    expect(find.text('norvex_login_tip'), findsOneWidget);
    expect(find.text('Login'), findsOneWidget);

    gFFI.dialogManager.dismissAll();
    await tester.pumpAndSettle();
    expect(find.text('Log in to connect'), findsNothing);
  });
}
