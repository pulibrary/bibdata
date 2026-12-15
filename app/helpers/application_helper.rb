module ApplicationHelper
  def bootstrap_class_for(flash_type)
    case flash_type
    when 'success'
      'alert-success'   # Green
    when 'error'
      'alert-danger'    # Red
    when 'alert'
      'alert-warning'   # Yellow
    when 'notice'
      'alert-info'      # Blue
    else
      flash_type.to_s
    end
  end

  def get_current_user!
    @current_user = User.from_omniauth(session[:omniauth]) if session[:omniauth]
  end

  def authenticate_user!
    redirect to '/' unless @current_user
  end

  def user_signed_in?
    
  end
end
