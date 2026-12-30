import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/common/widgets/login.dart';
import 'package:flutter_hbb/consts.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:flutter_hbb/utils/multi_window_manager.dart';

/// Whether the public server refused the connection for want of an account. It only says so in its own words, in English.
bool norvexNeedsLogin(String title, String text) =>
    title == 'Connection Error' &&
    text.toLowerCase().contains('log in') &&
    !bind.isDisableAccount();

/// Instead of the server's message, which does not say where to sign in.
void showNorvexLoginRequired(
    OverlayDialogManager dialogManager, VoidCallback reconnect) {
  dialogManager.dismissAll();
  dialogManager.show((setState, close, context) {
    cancel() {
      close();
      closeConnection();
    }

    login() async {
      if (await loginDialog() != true) return;
      if (isDesktop) {
        rustDeskWinManager.call(WindowType.Main, kWindowRefreshCurrentUser, '');
      }
      reconnect();
    }

    return CustomAlertDialog(
      title: null,
      content: SelectionArea(
          child:
              msgboxContent('info', 'Log in to connect', 'norvex_login_tip')),
      actions: [
        dialogButton('Cancel', onPressed: cancel, isOutline: true),
        dialogButton('Login', onPressed: login),
      ],
      onSubmit: login,
      onCancel: cancel,
    );
  }, tag: 'norvex-login-required');
}
