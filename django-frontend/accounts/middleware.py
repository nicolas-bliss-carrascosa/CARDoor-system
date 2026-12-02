import re

from django.conf import settings
from django.contrib.auth.views import redirect_to_login
from django.shortcuts import resolve_url


class LoginRequiredMiddleware:


    def __init__(self, get_response):
        self.get_response = get_response
        patterns = getattr(settings, "LOGIN_EXEMPT_URLS", [])
        self.exempt = [re.compile(p) for p in patterns]

    def __call__(self, request):
        if request.user.is_authenticated:
            return self.get_response(request)

        path = request.path_info
        login_path = resolve_url(settings.LOGIN_URL)

        if path == login_path or any(p.match(path) for p in self.exempt):
            return self.get_response(request)

        return redirect_to_login(request.get_full_path(), login_path)